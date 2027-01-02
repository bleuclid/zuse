//! Compatible handoff for the existing guide. Python's sorted, ASCII JSON is
//! part of the v1 integrity format, including the spaces after separators.
use super::*;
use sha2::{Digest, Sha256};
const CONTEXT: &[&str] = &[
    "zuse_revision",
    "baseline",
    "environment",
    "bottlenecks",
    "training_input",
    "holdout_input",
];
const AREAS: &[&str] = &[
    "Work and algorithms",
    "Libraries",
    "Memory and I/O",
    "Hot loops",
    "Concurrency",
    "Build",
];
const RESOURCES: &[&str] = &["peak_memory", "clean_build_time"];
fn canonical(v: &V) -> String {
    match v {
        V::Object(o) => {
            let mut keys: Vec<_> = o.keys().collect();
            keys.sort();
            format!(
                "{{{}}}",
                keys.into_iter()
                    .map(|k| format!("{}: {}", canonical(&json!(k)), canonical(&o[k])))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        V::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(", ")
        ),
        _ => v
            .to_string()
            .encode_utf16()
            .map(|c| {
                if c < 127 {
                    (c as u8 as char).to_string()
                } else {
                    format!("\\u{c:04x}")
                }
            })
            .collect(),
    }
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}
fn fingerprint() -> Result<String> {
    let mut h = Sha256::new();
    let mut sources = fs::read_dir(root().join("engine/src"))?
        .map(|e| e.map(|v| v.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    sources.retain(|p| p.extension().is_some_and(|x| x == "rs"));
    sources.sort();
    for file in [
        "OPTIMIZE.md",
        "engine/optimizations.json",
        "engine/Cargo.toml",
        "engine/Cargo.lock",
        "mcp/catalog.json",
    ]
    .into_iter()
    .map(PathBuf::from)
    .chain(sources)
    {
        let file = file.to_str().ok_or("non-UTF8 engine path")?;
        let s = fs::read_to_string(root().join(file))?.replace("\r\n", "\n");
        if file == "engine/optimizations.json"
            && s != include_str!("../optimizations.json").replace("\r\n", "\n")
        {
            return Err("catalog changed, rebuild engine".into());
        }
        h.update(s);
    }
    Ok(format!("{:x}", h.finalize()))
}
fn parser_digest(root: &Path) -> Result<String> {
    fn collect(dir: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
        for ent in fs::read_dir(dir)? {
            let ent = ent?;
            let kind = ent.file_type()?;
            if kind.is_dir() {
                collect(&ent.path(), paths)?
            } else if kind.is_file() {
                paths.push(ent.path())
            } else {
                return Err("unexpected parser file".into());
            }
        }
        Ok(())
    }
    let dir = root.join("zuse-research/zjson/parser");
    let mut files = vec![dir.join("Cargo.toml"), dir.join("build.rs")];
    collect(&dir.join("src"), &mut files)?;
    files.sort();
    let mut h = Sha256::new();
    for path in files {
        let data = if path.ends_with("Cargo.toml") {
            fs::read_to_string(&path)?
                .replace("\r\n", "\n")
                .into_bytes()
        } else {
            fs::read(&path)?
        };
        h.update(
            path.strip_prefix(root)?
                .to_str()
                .ok_or("invalid path")?
                .replace('\\', "/"),
        );
        h.update([0]);
        h.update(Sha256::digest(data));
    }
    let c: V = toml::from_str(&fs::read_to_string(root.join("Cargo.toml"))?)?;
    h.update(canonical(&json!([
        c["features"]["zjson-parse"],
        c["dependencies"]["zuse-json-parser"]
    ])));
    Ok(format!("{:x}", h.finalize()))
}
pub fn parser_action() -> &'static str {
    parser_action_at(&root())
}
pub(crate) fn parser_action_at(root: &Path) -> &'static str {
    if parser_digest(root).ok().as_deref()
        == Some("029ebc4e52491b152319cfd692d59d276e417cac026ac4624dcce1709edf8e72")
    {
        "benchmark_if_compatible"
    } else {
        "reverify_backend"
    }
}
fn checksum(v: &V) -> String {
    format!("{:x}", Sha256::digest(canonical(v)))
}
pub fn template(matches: &V) -> Result<V> {
    let mut scan = json!({});
    let mut candidates = json!({});
    for row in matches.as_array().ok_or("invalid scan")? {
        let name = row["workload"].as_str().ok_or("invalid workload")?;
        let mut info = json!({});
        for k in [
            "operation",
            "try_first",
            "method",
            "bundle",
            "parser_action",
            "locations",
            "locked_versions",
        ] {
            if let Some(v) = row.get(k) {
                info[k] = v.clone()
            }
        }
        if let Some(profiles) = row["profiles"].as_object() {
            info["profiles"] = json!(profiles.keys().collect::<Vec<_>>())
        }
        scan[name] = info;
        candidates[name] =
            json!({"status":"pending","reason":"","tests":"","training":"","confirmation":""});
    }
    let mut result = json!({"schema":1,"guide_sha256":fingerprint()?,"scan_sha256":checksum(&scan),"scan":scan,"candidates":candidates,"additional":{},"runtime_ratios":{"training":{},"confirmation":{}},"recommendation":{"verdict":"","reason":""},"fast_reference":"","runtime_comparison":"","final_checks":"","tradeoffs":""});
    for k in CONTEXT {
        result["context"][*k] = json!("")
    }
    for k in AREAS {
        result["areas"][*k] = json!("")
    }
    for k in RESOURCES {
        result["resources"][*k] = json!({"trial":"","measurements":""})
    }
    Ok(result)
}
fn filled(v: &V) -> bool {
    v.as_str().is_some_and(|s| {
        !matches!(
            s.trim().to_lowercase().as_str(),
            "" | "-" | "?" | "pending" | "todo" | "tbd" | "n/a" | "none" | "unknown"
        )
    })
}
pub fn validate(r: &V) -> Result<V> {
    if r["schema"] != 1
        || r["guide_sha256"] != fingerprint()?
        || r["scan_sha256"] != checksum(&r["scan"])
    {
        return Err("changed scan, guide or schema".into());
    }
    let mut issues = vec![];
    for (group, names) in [("context", CONTEXT), ("areas", AREAS)] {
        if !r[group].is_object() {
            return Err(format!("missing {group}").into());
        }
        for k in names {
            if !filled(&r[group][*k]) {
                issues.push(format!("missing {group}.{k}"))
            }
        }
    }
    for k in [
        "final_checks",
        "tradeoffs",
        "fast_reference",
        "runtime_comparison",
    ] {
        if !filled(&r[k]) {
            issues.push(format!("missing {k}"))
        }
    }
    let scan = r["scan"].as_object().ok_or("missing scan")?;
    let candidates = r["candidates"].as_object().ok_or("missing candidates")?;
    let extra = r["additional"].as_object().ok_or("missing additional")?;
    if scan.keys().any(|k| extra.contains_key(k)) {
        return Err("duplicate candidate in additional".into());
    }
    for k in scan.keys().filter(|k| !candidates.contains_key(*k)) {
        issues.push(format!("missing candidate {k}"))
    }
    for k in candidates.keys().filter(|k| !scan.contains_key(*k)) {
        issues.push(format!("move new candidate to additional: {k}"))
    }
    if candidates.is_empty() && extra.is_empty() {
        issues.push("no candidates".into())
    }
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (name, row) in candidates.iter().chain(extra) {
        let status = row["status"].as_str().unwrap_or("");
        if !filled(&json!(name)) || !row.is_object() {
            return Err("expected a named result object".into());
        }
        if !filled(&row["reason"]) {
            issues.push(format!("{name}: missing name or reason"))
        }
        *counts.entry(status.into()).or_default() += 1;
        let ok = match status {
            "control" => filled(&row["training"]),
            "kept" => ["tests", "training", "confirmation"]
                .iter()
                .all(|k| filled(&row[*k])),
            "rejected" => filled(&row["tests"]) || filled(&row["training"]),
            "inapplicable" => true,
            _ => false,
        };
        if !ok {
            issues.push(format!("{name}: unresolved status or missing evidence"))
        }
    }
    if counts.contains_key("kept")
        && r["context"]["training_input"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase()
            == r["context"]["holdout_input"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_lowercase()
    {
        issues.push("need distinct inputs".into())
    }
    let mut kept = false;
    for k in RESOURCES {
        let resource = &r["resources"][*k];
        let name = resource["trial"].as_str().unwrap_or("");
        let status = candidates
            .get(name)
            .or_else(|| extra.get(name))
            .and_then(|v| v["status"].as_str());
        if !filled(&resource["trial"])
            || !matches!(status, Some("kept" | "rejected"))
            || !filled(&resource["measurements"])
        {
            issues.push(format!("invalid resource trial {k}"))
        }
        kept |= status == Some("kept");
    }
    for phase in ["training", "confirmation"] {
        if !r["runtime_ratios"][phase].as_object().is_some_and(|o| {
            (!kept || !o.is_empty())
                && o.iter()
                    .all(|(k, v)| filled(&json!(k)) && v.as_f64().is_some_and(|f| f >= 1.))
        }) {
            issues.push(format!("invalid runtime ratios {phase}"))
        }
    }
    if !filled(&r["recommendation"]["reason"])
        || !matches!(
            r["recommendation"]["verdict"].as_str(),
            Some("keep" | "conditional" | "revert" | "insufficient_evidence")
        )
    {
        issues.push("invalid recommendation".into())
    }
    Ok(
        json!({"complete":issues.is_empty(),"matched":scan.len(),"additional":extra.len(),"outcomes":counts,"issues":issues}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checksum_encoding() {
        assert_eq!(
            canonical(&json!({"z":[true,null],"a":"é🙂"})),
            r#"{"a": "\u00e9\ud83d\ude42", "z": [true, null]}"#
        );
    }
    #[test]
    fn tested_parser() {
        assert_eq!(parser_action(), "benchmark_if_compatible")
    }
    #[test]
    fn changed_scan() {
        let mut t = template(&json!([])).unwrap();
        assert_eq!(validate(&t).unwrap()["complete"], false);
        t["scan"]["changed"] = json!({});
        assert!(validate(&t).is_err());
    }
}
