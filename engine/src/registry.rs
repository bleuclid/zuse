//! Validate MCP leads and isolate Cargo fetch from the project and its build scripts.
use super::*;
const NAME: &str = r"[a-zA-Z][a-zA-Z0-9_-]{0,63}";
const VERSION: &str = r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-zA-Z0-9.-]+)?(?:\+[a-zA-Z0-9.-]+)?";
fn valid(name: &str, ver: &str) -> bool {
    ver.len() <= 100
        && Regex::new(&format!("^{NAME}$")).unwrap().is_match(name)
        && Regex::new(&format!("^{VERSION}$")).unwrap().is_match(ver)
}
fn items(text: &str) -> Vec<V> {
    let re = Regex::new(&format!(
        r"(?m)^({NAME}) ({VERSION}) \| (\d+) dependents \| ([^\n]+)\n  ([^\n]+)"
    ))
    .unwrap();
    re.captures_iter(text).filter_map(|m|{
 if m[4].contains(" | yanked") || !valid(&m[1],&m[2]){return None}
 let count=m[3].parse::<u64>().ok()?;
 Some(json!({"name":m[1],"version":m[2],"dependents":count,"license":clip(m[4].split(" | ").next()?,120),"description":clip(&m[5],160),"evidence":[]}))
 }).collect()
}
pub fn resolve(call: &mut Ask, name: &str) -> Result<V> {
    if !valid(name, "1.0.0") {
        return Err("invalid registry name".into());
    }
    if let Ok(txt) = call("search_crates", json!({"query":name,"limit":20})) {
        if let Some(v) = items(&txt).into_iter().find(|v| v["name"] == name) {
            return Ok(v);
        }
        if txt
            .lines()
            .any(|l| l.starts_with(&format!("{name} ")) && l.contains(" | yanked"))
        {
            return Err("yanked release".into());
        }
    }
    let text = call("compare_crates", json!({"crates":[name]}))?;
    let mut lines = text.lines();
    let split = Regex::new(r"\s{2,}")?;
    let fields: BTreeMap<_, _> = split
        .split(lines.next().unwrap_or_default())
        .zip(split.split(lines.next().unwrap_or_default()))
        .collect();
    let version = fields.get("version").copied().unwrap_or_default();
    if fields.get("crate") != Some(&name) || !valid(name, version) || text.contains("yanked") {
        return Err("exact crate missing".into());
    }
    Ok(
        json!({"name":name,"version":version,"dependents":fields.get("dependents").ok_or("missing dependents")?.parse::<u64>()?,"license":clip(fields.get("license").unwrap_or(&"unknown"),120),"description":"","evidence":[]}),
    )
}
type Existing = BTreeMap<String, V>;
pub fn hosted_candidate(hit: &V, existing: &Existing) -> V {
    let mut rows = vec![];
    if let Some(name) = hosted::candidate(&hit["entry"]) {
        if !existing.contains_key(&name) {
            if let Some(mut row) = items(s(&hit["live"]["search_crates"]))
                .into_iter()
                .find(|v| v["name"] == name)
            {
                row["evidence"] = json!([format!("catalog {}", s(&hit["operation"]))]);
                rows.push(row)
            }
        }
    }
    json!({"candidates":rows,"missed":[]})
}
pub fn discover(call: &mut Ask, phrases: &[String], plan: &V, trace: &V, existing: &Existing) -> V {
    let mut found: Vec<V> = vec![];
    let mut missed = vec![];
    let mut seen = BTreeSet::new();
    for q in phrases
        .iter()
        .cloned()
        .chain(
            arr(&plan["operations"])
                .iter()
                .map(|o| s(o).replace('-', " ")),
        )
        .filter(|q| seen.insert(q.clone()))
        .take(4)
    {
        match call("search_crates", json!({"query":clip(&q,160),"limit":6})) {
            Ok(text) => {
                for mut item in items(&text) {
                    let name = s(&item["name"]);
                    if existing.contains_key(name) {
                        continue;
                    }
                    let reason = json!(format!("query {}", clip(&q, 100)));
                    if let Some(row) = found.iter_mut().find(|v| v["name"] == name) {
                        if row["version"] == item["version"]
                            && !arr(&row["evidence"]).contains(&reason)
                        {
                            row["evidence"].as_array_mut().unwrap().push(reason);
                        }
                    } else {
                        item["evidence"] = json!([reason]);
                        found.push(item)
                    }
                }
            }
            Err(_) => missed.push(q),
        }
    }
    let mut names = BTreeSet::new();
    for row in arr(&plan["benchmarks"]["rows"])
        .iter()
        .chain(arr(&trace["candidates"]))
    {
        let name = s(&row["crate"]);
        if !names.insert(name)
            || existing.contains_key(name)
            || matches!(name, "std" | "custom" | "baseline" | "core")
        {
            continue;
        }
        if names.len() > 10 {
            break;
        }
        let reason = row["operation"]
            .as_str()
            .map_or_else(|| "function".to_owned(), |op| format!("measured {op}"));
        if let Some(hit) = found.iter_mut().find(|v| v["name"] == name) {
            hit["evidence"].as_array_mut().unwrap().push(json!(reason))
        } else if let Ok(mut hit) = resolve(call, name) {
            hit["evidence"] = json!([reason]);
            found.push(hit)
        } else {
            missed.push(name.to_owned())
        }
    }
    found.sort_by_key(|v| {
        let reasons = arr(&v["evidence"]);
        std::cmp::Reverse((
            reasons.iter().any(|r| s(r).starts_with("measured ")),
            reasons.len(),
            v["dependents"].as_u64(),
        ))
    });
    json!({"candidates":found,"missed":missed})
}
pub fn fetch(hit: &V) -> Result<V> {
    let (name, ver) = (s(&hit["name"]), s(&hit["version"]));
    if !valid(name, ver) {
        return Err("expected an exact registry release".into());
    }
    let start = Instant::now();
    let root = tempfile::Builder::new().prefix("zuse-fetch-").tempdir()?;
    fs::write(root.path().join("lib.rs"), "")?;
    fs::write(root.path().join("Cargo.toml"),format!("[workspace]\n[package]\nname=\"zuse-registry-probe\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n[dependencies]\n\"{name}\"=\"={ver}\"\n"))?;
    for offline in [true, false] {
        let mut cmd = Command::new("cargo");
        cmd.args(["fetch", "--quiet"])
            .current_dir(root.path())
            .env("CARGO_NET_RETRY", "1")
            .env("CARGO_HTTP_TIMEOUT", "25");
        if offline {
            cmd.arg("--offline");
        }
        if child(&mut cmd, vec![], 100).is_err() {
            continue;
        }
        let lock: V = toml::from_str(&fs::read_to_string(root.path().join("Cargo.lock"))?)?;
        let pkgs = arr(&lock["package"]);
        if !pkgs.iter().any(|p| {
            p["name"] == name
                && p["version"] == ver
                && p["source"] == "registry+https://github.com/rust-lang/crates.io-index"
                && !s(&p["checksum"]).is_empty()
        }) {
            return Err("registry lock mismatch".into());
        }
        return Ok(
            json!({"pins":{(name):ver},"offline":offline,"seconds":start.elapsed().as_secs_f64(),"packages":pkgs.len()-1}),
        );
    }
    Err("Cargo fetch failed".into())
}
fn entries(text: &str) -> Result<Existing> {
    let doc: V = toml::from_str(text)?;
    let mut out = BTreeMap::new();
    let mut tables = vec![
        (String::new(), &doc),
        ("workspace/".into(), &doc["workspace"]),
    ];
    if let Some(targets) = doc["target"].as_object() {
        tables.extend(
            targets
                .iter()
                .map(|(name, x)| (format!("target/{name}/"), x)),
        )
    }
    for (prefix, value) in tables {
        for group in ["dependencies", "build-dependencies", "dev-dependencies"] {
            if let Some(deps) = value[group].as_object() {
                for (name, val) in deps {
                    out.insert(format!("{prefix}{group}/{name}"), val.clone());
                }
            }
        }
    }
    Ok(out)
}
fn registry_entries(text: &str) -> Result<impl Iterator<Item = (String, V)>> {
    Ok(entries(text)?.into_iter().filter_map(|(k, v)| {
        let mut parts = k.rsplit('/');
        let dep = parts.next()?;
        if parts.next()? != "dependencies"
            || ["git", "path", "registry", "registry-index", "workspace"]
                .iter()
                .any(|f| v.get(*f).is_some())
        {
            return None;
        }
        Some((
            v["package"].as_str().unwrap_or(dep).into(),
            if v.is_string() {
                v
            } else {
                v["version"].clone()
            },
        ))
    }))
}
pub fn direct(text: &str) -> Result<Existing> {
    Ok(registry_entries(text)?.collect())
}
pub fn check_trial(hit: &V, before: &str, after: &str) -> Result<bool> {
    let name = s(&hit["name"]);
    let version = s(&hit["version"]);
    if !valid(name, version) {
        return Ok(false);
    }
    // Do not collapse repeated package names across target tables or aliases.
    let pin = json!(format!("={version}"));
    let has_pin = |text: &str| -> Result<bool> {
        Ok(registry_entries(text)?.any(|(package, spec)| package == name && spec == pin))
    };
    Ok(!has_pin(before)? && has_pin(after)?)
}

// A new or deleted file has an empty dependency table on one side. Never
// follow a project-controlled symlink, including in a member's parent path.
fn manifest(root: &Path, relative: &Path) -> Result<Option<String>> {
    let mut path = root.to_owned();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err("invalid manifest path".into());
        };
        path.push(name);
        match path.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => return Err("symlink in manifest path".into()),
            Ok(meta) if path == root.join(relative) && !meta.is_file() => {
                return Err("expected a regular manifest file".into());
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(Some(fs::read_to_string(path)?))
}

pub fn changes(base: &Path, work: &Path, paths: &[PathBuf], trial: Option<&V>) -> Result<V> {
    let mut dependencies = json!({});
    let mut pinned = None;
    for path in paths {
        if path.file_name().is_none_or(|n| n != "Cargo.toml") {
            continue;
        }
        let name = path.to_str().ok_or("non-UTF8 manifest path")?;
        let old = manifest(base, path)?;
        let new = manifest(work, path)?;
        if old.is_none() && new.is_none() {
            return Err("changed manifest absent in both trees".into());
        }
        if old == new {
            continue;
        }
        let before = old.as_deref().unwrap_or_default();
        let after = new.as_deref().unwrap_or_default();
        dependencies[name] = package_changes(before, after)?;
        if let Some(hit) = trial {
            if pinned.is_none() && check_trial(hit, before, after)? {
                pinned = Some(name);
            }
        }
    }
    if trial.is_some() && pinned.is_none() {
        return Err("missing exact registry pin in changed Cargo manifests".into());
    }
    Ok(json!({"dependencies": dependencies, "manifest": pinned}))
}
pub fn package_changes(before: &str, after: &str) -> Result<V> {
    let a = entries(before)?;
    let b = entries(after)?;
    let mut changes = json!({});
    for k in a.keys().chain(b.keys()) {
        if a.get(k) != b.get(k) {
            changes[k] = json!(if !a.contains_key(k) {
                "added"
            } else if !b.contains_key(k) {
                "removed"
            } else {
                "modified"
            });
        }
    }
    Ok(changes)
}
