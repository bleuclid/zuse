//! Public catalog hints, local source research and exact-version crate trials.
use super::*;
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "catalog_mcp.rs"]
pub(crate) mod catalog;
#[path = "export.rs"]
mod export;
#[path = "portfolio.rs"]
mod portfolio;
#[path = "registry.rs"]
mod registry;
#[path = "retrieval.rs"]
mod retrieval;
#[cfg(test)]
#[path = "test_catalog_mcp.rs"]
mod test_catalog;
#[cfg(test)]
#[path = "test_portfolio.rs"]
mod test_portfolio;
#[cfg(test)]
#[path = "test_registry.rs"]
mod test_registry;
#[cfg(test)]
#[path = "test_retrieval.rs"]
mod test_retrieval;
#[cfg(test)]
use registry::check_trial;
pub use registry::{changes, fetch, package_changes};
pub use retrieval::{hits, words};
type Ask<'a> = dyn FnMut(&str, V) -> Result<String> + 'a;
fn s(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
fn arr(v: &V) -> &[V] {
    v.as_array().map_or(&[], |x| x)
}
fn clip(t: &str, n: usize) -> &str {
    // Every scalar takes at least one byte. For ASCII prefixes the byte and
    // scalar offsets coincide, even if later text contains non-ASCII bytes.
    if t.len() <= n {
        return t;
    }
    if t.as_bytes()[..n].is_ascii() {
        return &t[..n];
    }
    &t[..t.char_indices().nth(n).map_or(t.len(), |x| x.0)]
}
fn stale(attempts: &[bool]) -> usize {
    attempts.iter().rev().take_while(|x| !**x).count()
}
fn child(cmd: &mut Command, input: Vec<u8>, timeout: u64) -> Result<Vec<u8>> {
    let mut proc = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut stdin = proc.stdin.take().unwrap();
    let stdout = proc.stdout.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let reader = std::thread::spawn(move || {
        let mut v = vec![];
        stdout.take(4_194_305).read_to_end(&mut v).map(|_| v)
    });
    let start = Instant::now();
    loop {
        if let Some(status) = proc.try_wait()? {
            if !status.success() {
                return Err("research command failed".into());
            }
            writer.join().map_err(|_| "writer failed")??;
            let out = reader.join().map_err(|_| "reader failed")??;
            if out.len() > 4_194_304 {
                return Err("oversized research output".into());
            }
            return Ok(out);
        }
        if start.elapsed() > Duration::from_secs(timeout) {
            let _ = proc.kill();
            let _ = proc.wait();
            return Err("research command timeout".into());
        }
        std::thread::sleep(Duration::from_millis(5))
    }
}
pub fn enrich(job: &mut V, cfg: &V, project: &Path) -> Result<()> {
    let mut profile = job["profile"].clone();
    let context = retrieval::read_bounded(project, "src/contracts.rs").unwrap_or_default();
    let local = cfg.get("mcp").is_some()
        && ["ZUSE_HOME", "ZUSE_DB"]
            .iter()
            .all(|k| env::var_os(k).is_some_and(|v| !v.is_empty()));
    let args: Vec<String> =
        serde_json::from_value(cfg.get("mcp").cloned().unwrap_or_else(|| json!([])))?;
    let existing = if cfg["registry_trials"] == true && project.join("Cargo.toml").is_file() {
        registry::direct(&fs::read_to_string(project.join("Cargo.toml"))?)?
    } else {
        BTreeMap::new()
    };
    let timeout = cfg["timeout"].as_u64().unwrap_or(20).min(20);
    let mut cache = BTreeMap::new();
    if let Some(op) = job["research"]["operation"].as_str() {
        cache.insert(op.to_owned(), job["research"].clone());
    }
    for (i, row) in profile["bottlenecks"]
        .as_array_mut()
        .ok_or("missing bottlenecks")?
        .iter_mut()
        .enumerate()
    {
        if !row.is_object() {
            return Err("invalid hotspot".into());
        }
        for field in [
            "research",
            "research_source",
            "retrieval",
            "research_unavailable",
            "portfolio",
            "registry",
            "algorithm_study",
        ] {
            row.as_object_mut().unwrap().remove(field);
        }
        let mut attempts = vec![];
        let mut notes = vec![];
        for cycle in arr(&job["history"]) {
            let experiments = cycle
                .get("experiments")
                .and_then(V::as_array)
                .map_or(std::slice::from_ref(cycle), Vec::as_slice);
            let prior: Vec<_> = experiments
                .iter()
                .filter(|x| x["target"] == row["id"])
                .collect();
            if !prior.is_empty() {
                attempts.push(prior.iter().any(|x| x["decision"] == "champion"));
                notes.extend(prior.iter().map(|x| s(&x["notes"])));
            }
        }
        let code = retrieval::source_at(project, s(&row["location"])).unwrap_or_default();
        let phrases = retrieval::queries(row, &code, &context, stale(&attempts));
        if local {
            let mut call =
                |tool: &str, args_in: V| catalog::local(&args, project, timeout, tool, args_in);
            let plan = portfolio::advise(&mut call, row, &code, &phrases, &attempts);
            let read_source = cfg["mcp_read_source"] == true;
            let trace = retrieval::retrieve(&mut call, row, &code, &phrases, &plan, read_source);
            if cfg["registry_trials"] == true {
                row["registry"] = registry::discover(&mut call, &phrases, &plan, &trace, &existing);
            }
            if i == 0 && cfg["algorithm_research"] == true {
                row["algorithm_study"] =
                    planning::study(&mut call, &trace, &json!(notes), read_source);
            }
            row["portfolio"] = plan;
            row["research"] = trace["brief"].clone();
            row["research_source"] = json!("local");
            row["retrieval"] = trace;
        } else {
            let plan = portfolio::advise(&mut catalog::offline, row, &code, &phrases, &attempts);
            for op in arr(&plan["operations"]) {
                let Some(name) = scan::lookup(s(op))?["operation"]
                    .as_str()
                    .map(str::to_owned)
                else {
                    continue;
                };
                if !cache.contains_key(&name) {
                    cache.insert(
                        name.clone(),
                        hosted::research(&name, cfg["hosted_mcp"] == true)?,
                    );
                }
                let hit = &cache[&name];
                row["research_source"] = hit["source"].clone();
                row["research"] = json!(catalog::brief(hit));
                if cfg["registry_trials"] == true && hit["source"] == "hosted" {
                    row["registry"] = registry::hosted_candidate(hit, &existing);
                }
                if row["id"] == job["target"] {
                    job["research"] = hit.clone();
                }
                break;
            }
            row["portfolio"] = plan;
            if !args.is_empty() {
                row["research_unavailable"] =
                    json!("Set ZUSE_HOME and ZUSE_DB for local MCP research");
            }
        }
        if row["id"] == job["target"] {
            for field in [
                "portfolio",
                "registry",
                "retrieval",
                "algorithm_study",
                "research_source",
                "research_unavailable",
            ] {
                if let Some(v) = row.get(field) {
                    job[field] = v.clone();
                }
            }
            if local {
                job["research"] = json!({"operation":row["portfolio"]["operations"][0],"source":"local","brief":row["research"]})
            }
        }
    }
    job["profile"] = profile;
    Ok(())
}
pub fn run(args: &[String]) -> Result<V> {
    match args{
 []=>Ok(json!(catalog::entries().as_object().unwrap().keys().collect::<Vec<_>>())),
 [op]=>hosted::research(op,false),
 [op,flag] if flag=="--hosted"=>hosted::research(op,true),
 [cmd,binary,dest] if cmd=="export"=>export::run(binary,Path::new(dest)),
 [cmd,flag,binary,name] if cmd=="fetch" && flag=="--mcp"=>{let root=env::current_dir()?;let mut call=|tool:&str,params:V|catalog::local(std::slice::from_ref(binary),&root,20,tool,params);fetch(&registry::resolve(&mut call,name)?)},
 [cmd,before,after] if cmd=="diff"=>package_changes(&fs::read_to_string(before)?,&fs::read_to_string(after)?),
 [cmd,project,path,cfg] if cmd=="profile"=>{let p=read(Path::new(path))?;let mut job=json!({"target":p["bottlenecks"][0]["id"],"profile":p});enrich(&mut job,&read(Path::new(cfg))?,Path::new(project))?;Ok(job)},
 _=>Err("research [OP [--hosted] | export BIN DEST | fetch --mcp BIN NAME | diff BEFORE AFTER | profile PROJECT PROFILE CONFIG]".into())
 }
}
