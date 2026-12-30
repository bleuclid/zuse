//! Optional evidence. Counter samples never substitute for paired timings.
use super::*;
use regex::Regex;
use sha2::{Digest, Sha256};

pub(super) fn metrics(stderr: &[u8], stdout: &[u8], expected: &str) -> Result<Option<[u64; 6]>> {
    if format!("{:x}", Sha256::digest(stdout)) != expected {
        return Err("hardware sample changed output".into());
    }
    let text = String::from_utf8_lossy(stderr);
    let Some((_, data)) = text.rsplit_once("METRICS ") else {
        return Ok(None);
    };
    let values = data
        .split_whitespace()
        .map(str::parse::<u64>)
        .collect::<std::result::Result<Vec<_>, _>>();
    Ok(values
        .ok()
        .and_then(|v| <[u64; 6]>::try_from(v).ok())
        .filter(|v| v[0] > 0 && v[1] > 0))
}
pub(crate) fn hardware(cfg: &V, folder: &Path, baseline: &V) -> Result<V> {
    if !cfg!(target_os = "macos") {
        return Ok(json!({"unavailable":"Process counters currently require macOS"}));
    }
    let mut out = json!({});
    let timeout = cfg["timeout"].as_u64().unwrap_or(120);
    for key in ["train", "validation"] {
        let args: Vec<String> = serde_json::from_value(cfg[key].clone())?;
        let expected = baseline[key]["output"]
            .as_str()
            .ok_or("missing baseline digest")?;
        let mut samples = Vec::new();
        for _ in 0..3 {
            let proc = std::process::Command::new(env::current_exe()?)
                .args(["counters", &timeout.to_string()])
                .args(&args)
                .current_dir(folder)
                .env("CARGO_TARGET_DIR", folder.join("target"))
                .output();
            let Ok(proc) = proc else {
                return Ok(json!({"unavailable":"counter helper unavailable"}));
            };
            if !proc.status.success() {
                return Ok(json!({"unavailable":"child failed or counters unavailable"}));
            }
            let Some(v) = metrics(&proc.stderr, &proc.stdout, expected)? else {
                return Ok(json!({"unavailable":"missing hardware counters"}));
            };
            samples.push(v);
        }
        let [i, c, r, f, v, z] = std::array::from_fn(|k| {
            samples.sort_unstable_by_key(|s| s[k]);
            samples[1][k]
        });
        out[key] = json!({"instructions":i,"cycles":c,"IPC":((i as f64/c as f64)*1000.).round()/1000.,"rss_bytes":r,"minor_faults":f,"context_switches":v.saturating_add(z)});
    }
    Ok(out)
}
pub(crate) fn study(
    mut call: impl FnMut(&str, V) -> Result<String>,
    trace: &V,
    notes: &V,
    read_source: bool,
) -> V {
    let terms = Regex::new(r"\[(?:search|rival): ([a-zA-Z0-9 +_-]{3,80})\]").unwrap();
    let recent = rows(notes)
        .iter()
        .rev()
        .filter_map(V::as_str)
        .find(|n| terms.is_match(n))
        .unwrap_or_default();
    let mut queries = vec![];
    for q in terms.captures_iter(recent).map(|c| c[1].to_owned()).chain(
        rows(&trace["queries"])
            .iter()
            .filter_map(V::as_str)
            .map(str::to_string),
    ) {
        if !queries.contains(&q) {
            queries.push(q)
        }
        if queries.len() == 2 {
            break;
        }
    }
    let mut leads = vec![];
    let mut groups = vec![];
    let names = Regex::new(r"(?m)^([a-zA-Z0-9_-]+) [0-9]+\.").unwrap();
    for q in queries {
        let crates = call("search_crates", json!({"query":q,"limit":3})).unwrap_or_default();
        let catalog = call("get_benchmarks", json!({"operation":q})).unwrap_or_default();
        let benchmark = if catalog.starts_with("# ") {
            catalog.chars().take(820).collect::<String>()
        } else {
            "No matched timing".into()
        };
        leads.push(json!({"query":q,"crates":crates.chars().take(420).collect::<String>(),"benchmark":benchmark}));
        let reply = call("search_functions", json!({"query":q,"limit":20})).unwrap_or_default();
        let mut hits = research::hits(&reply, &q, false);
        for name in names.captures_iter(&crates).take(2) {
            let key = research::words(&q)
                .into_iter()
                .max_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)))
                .unwrap_or_else(|| "new".into());
            let more = call(
                "search_functions",
                json!({"query":key,"crate":&name[1],"limit":8}),
            )
            .unwrap_or_default();
            hits.extend(research::hits(&more, &key, false));
        }
        hits.sort_by_key(|r| {
            (
                std::cmp::Reverse(rows(&r["terms"]).len()),
                r["private"] == true,
            )
        });
        hits.truncate(8);
        groups.push(hits)
    }
    let mut candidates = vec![];
    for i in 0..8 {
        for g in &groups {
            if let Some(v) = g.get(i) {
                candidates.push(v.clone())
            }
        }
    }
    let mut excerpts: Vec<V> = vec![];
    if read_source {
        let function = Regex::new(r"\bfn\s+\w+[^;{]*\{").unwrap();
        for item in candidates.iter().take(8) {
            if excerpts.iter().any(|x| x["crate"] == item["crate"]) {
                continue;
            }
            let (Some(name), Some(version)) = (item["crate"].as_str(), item["version"].as_str())
            else {
                continue;
            };
            let mut key = json!({"crate":name,"version":version,"file":item["file"],"line":item["line"],"max_lines":90});
            let Ok(text) = call("read_source", key.clone()) else {
                continue;
            };
            let body = text.chars().take(4200).collect::<String>();
            if body.starts_with(&format!("{name}@{version} (sha256 verified)\n"))
                && function.is_match(&body)
            {
                key.as_object_mut().unwrap().remove("max_lines");
                key["body"] = json!(body);
                excerpts.push(key);
            }
            if excerpts.len() == 2 {
                break;
            }
        }
    }
    candidates.truncate(6);
    json!({"leads":leads,"functions":candidates,"untrusted_sources":excerpts})
}
