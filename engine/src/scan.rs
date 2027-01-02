//! Scan Rust projects without executing source or following links.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
pub fn lookup(query: &str) -> Result<V> {
    let catalog = research::catalog::entries();
    let key = query.trim().to_lowercase();
    let op = key
        .replace('_', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    // Research IDs and MCP topics have different names. A topic is a lead,
    // never evidence that the catalog implementation wins in this project.
    let op = match op.as_str() {
        "allocator" => "memory-allocator",
        "base64-encode" | "base64-decode" => "base64",
        "byte-sort" => "radix-sort",
        "full-sort" => "comparison-sort",
        "deflate-memory" => "deflate-gzip",
        "event-loop" => "async-runtime-overhead",
        "glob" => "glob-matching",
        "identifier-case" => "case-conversion",
        "integer-format" => "integer-formatting",
        "jpeg" => "image-codecs",
        "json-paths" => "jsonpath-query",
        "key-counts" => "group-and-count",
        "literal-search" => "substring-search",
        "lz4" => "fast-compression",
        "multi-search" => "multi-pattern-search",
        "normalization" => "unicode-normalization",
        "pagination" => "top-k-selection",
        "percentiles" => "statistics-summary",
        "typed-json" => "json-typed",
        "utf8" => "utf8-validation",
        other => other,
    };
    let rows = catalog.as_object().ok_or("missing operations")?;
    if let Some(hit) = rows.get(op) {
        return Ok(json!({"operation":op,"entry":hit}));
    }
    for (name, row) in rows {
        if row["aliases"].as_array().is_some_and(|a| {
            a.iter()
                .any(|q| q.as_str().is_some_and(|s| s.to_lowercase() == key))
        }) {
            return Ok(json!({"operation":name,"entry":row}));
        }
    }
    Ok(V::Null)
}
pub(crate) fn list(root: &Path, dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let mut dirs = vec![];
    let mut local = vec![];
    for f in fs::read_dir(dir)? {
        let f = f?;
        let kind = f.file_type()?;
        let name = f.file_name();
        if name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        if kind.is_dir() && !matches!(name.to_str(), Some("target" | "vendor" | "node_modules")) {
            dirs.push(f.path())
        }
        if kind.is_file() && name.as_encoded_bytes().ends_with(b".rs") {
            local.push(f.path().strip_prefix(root)?.to_owned())
        }
    }
    local.sort();
    files.extend(local);
    dirs.sort();
    for child in dirs {
        list(root, &child, files)?
    }
    Ok(())
}
pub fn project(root: &Path) -> Result<V> {
    scan(root, None)
}
pub fn profile(root: &Path) -> Result<V> {
    let mut elapsed = 0;
    let start = std::time::Instant::now();
    let _ = scan(root, Some(&mut elapsed))?;
    let share = 100. * elapsed as f64 / start.elapsed().as_nanos() as f64;
    Ok(
        json!({"source":"Instant, inclusive source traversal and signal matching","bottlenecks":[{"resource":"cpu/io","id":"scan","location":"engine/src/scan.rs","operation":"multi-search","share_pct":share,"evidence":format!("{elapsed} ns reading and matching Rust files")}]}),
    )
}
fn scan(root: &Path, timing: Option<&mut u128>) -> Result<V> {
    let manifest = root.join("Cargo.toml");
    if !manifest.symlink_metadata()?.is_file() {
        return Err("expected regular Cargo.toml".into());
    }
    let lock = root.join("Cargo.lock");
    let mut packages = BTreeMap::<String, BTreeSet<String>>::new();
    if lock.try_exists()? && lock.symlink_metadata()?.is_file() {
        let data = toml::from_str::<V>(&fs::read_to_string(lock)?)?;
        for pkg in data["package"].as_array().into_iter().flatten() {
            packages
                .entry(pkg["name"].as_str().ok_or("missing name")?.to_owned())
                .or_default()
                .insert(pkg["version"].as_str().ok_or("missing version")?.to_owned());
        }
    }
    let catalog: V = serde_json::from_str(include_str!("../optimizations.json"))?;
    let rows = catalog["optimizations"]
        .as_array()
        .ok_or("invalid catalog")?;
    let mut keys = rows
        .iter()
        .flat_map(|r| r["signals"].as_array().unwrap())
        .filter_map(V::as_str)
        .filter(|k| *k != "Cargo.toml" && !k.is_empty())
        .collect::<Vec<_>>();
    keys.sort_by_key(|k| (std::cmp::Reverse(k.chars().count()), *k));
    keys.dedup();
    let start = std::time::Instant::now();
    let matcher = aho_corasick::AhoCorasick::builder()
        .match_kind(aho_corasick::MatchKind::LeftmostLongest)
        .kind(Some(aho_corasick::AhoCorasickKind::ContiguousNFA))
        .build(&keys)?;
    let mut hits = BTreeMap::from([(
        "Cargo.toml",
        vec![json!({"file":"Cargo.toml","line":1,"signal":"Cargo.toml"})],
    )]);
    let mut files = vec![];
    list(root, root, &mut files)?;
    for file in files {
        let bytes = fs::read(root.join(&file))?;
        for (i, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for signal in signals(&matcher, &keys, line) {
                let locs = hits.entry(signal).or_default();
                if locs.len() < 3 {
                    locs.push(json!({"file":file,"line":i+1,"signal":signal}));
                }
            }
        }
    }
    if let Some(ns) = timing {
        *ns = start.elapsed().as_nanos()
    }
    let mut found = vec![];
    for row in rows {
        let locations: Vec<_> = row["signals"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| hits.get(s.as_str()?))
            .flatten()
            .collect();
        let versions: BTreeMap<_, _> = row["crates"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| packages.get_key_value(s.as_str()?))
            .collect();
        if locations.is_empty() && versions.is_empty() {
            continue;
        }
        let mut entry = row.clone();
        entry["locations"] = json!(locations);
        entry["locked_versions"] = json!(versions);
        if entry.get("parser_action").is_some() {
            entry["parser_action"] = json!(crate::checklist::parser_action());
        }
        found.push(entry);
    }
    found.sort_by(|a, b| {
        fn key(row: &V) -> (bool, bool, &str) {
            (
                row["locations"].as_array().unwrap().is_empty(),
                row["locked_versions"].as_object().unwrap().is_empty(),
                row["operation"].as_str().unwrap(),
            )
        }
        key(a).cmp(&key(b))
    });
    Ok(V::Array(found))
}
fn signals<'a>(
    matcher: &aho_corasick::AhoCorasick,
    keys: &[&'a str],
    line: &str,
) -> BTreeSet<&'a str> {
    matcher
        .find_iter(line)
        .map(|m| keys[m.pattern().as_usize()])
        .collect()
}

#[cfg(test)]
// Earliest match, then longest signal. Each location is recorded once per line.
fn find<'a>(keys: &[&'a str], mut line: &str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    while !line.is_empty() {
        let Some((pos, key)) = keys
            .iter()
            .filter_map(|&k| line.find(k).map(|p| (p, k)))
            .min_by_key(|&(p, _)| p)
        else {
            break;
        };
        seen.insert(key);
        line = &line[pos + key.len()..];
    }
    seen
}

#[test]
fn overlapping_patterns() {
    let keys = ["abc", "ab", "bc", "x", "é"];
    let matcher = aho_corasick::AhoCorasick::builder()
        .match_kind(aho_corasick::MatchKind::LeftmostLongest)
        .build(keys)
        .unwrap();
    for a in ["", "abc", "bc", "axb", "é", "中", "ababc", "__"] {
        for b in ["cx", "c", "abbc", "xx", "中é", ""] {
            let s = format!("{a}{b}");
            assert_eq!(signals(&matcher, &keys, &s), find(&keys, &s));
        }
    }
}

#[test]
fn catalog_routes() {
    assert_eq!(
        lookup("multi-search").unwrap()["operation"],
        "multi-pattern-search"
    );
    assert_eq!(lookup("UTF8").unwrap()["operation"], "utf8-validation");
    assert_eq!(lookup("unknown.private.project").unwrap(), V::Null);
}

pub fn profiles(key: Option<&str>) -> Result<V> {
    let catalog: V = serde_json::from_str(include_str!("../optimizations.json"))?;
    let mut result = json!({});
    for r in catalog["optimizations"].as_array().ok_or("missing rows")? {
        if let Some(entries) = r["profiles"].as_object() {
            for (k, v) in entries {
                if key.is_none_or(|name| k == name) {
                    result[k] = v.clone()
                }
            }
        }
    }
    if let Some(name) = key {
        if result.get(name).is_none() {
            result[name] = json!({"action":"keep_original","reason":"Unknown profile"});
        }
    }
    Ok(result)
}
pub fn filter(args: &[String]) -> Result<V> {
    let mut args = args.iter();
    let mut path = None;
    let mut filters = vec![];
    let mut do_summary = false;
    while let Some(k) = args.next() {
        match k.as_str() {
            "--project" => path = Some(Path::new(args.next().ok_or("missing project")?)),
            "--operation" | "--bundle" | "--area" => {
                filters.push((&k[2..], args.next().ok_or("missing filter")?))
            }
            "--summary" => do_summary = true,
            "--json" => (),
            _ => return Err(format!("unknown filter {k}").into()),
        }
    }
    let mut result = if let Some(p) = path {
        project(p)?
    } else {
        let mut catalog: V = serde_json::from_str(include_str!("../optimizations.json"))?;
        let mut rows = catalog["optimizations"].take();
        for r in rows.as_array_mut().ok_or("missing catalog rows")? {
            if r.get("parser_action").is_some() {
                r["parser_action"] = json!(crate::checklist::parser_action());
            }
        }
        rows
    };
    let rows = result.as_array_mut().ok_or("invalid scan")?;
    rows.retain(|r| {
        filters
            .iter()
            .all(|(k, v)| r[*k].as_str() == Some(v.as_str()))
    });
    if !do_summary {
        return Ok(result);
    }
    summarize(rows)
}
pub(crate) fn summarize(rows: &[V]) -> Result<V> {
    let mut groups = Vec::<V>::new();
    for r in rows {
        let op = &r["operation"];
        let i=groups.iter().position(|g|g["operation"]==*op).unwrap_or_else(||{
            groups.push(json!({"operation":op,"comparisons":0,"locations":[],"locked_versions":{},"bundles":[],"origins":[],"baselines":[]}));
            groups.len()-1
        });
        let g = &mut groups[i];
        g["comparisons"] = json!(g["comparisons"].as_u64().unwrap() + 1);
        if let Some(a) = r.get("parser_action") {
            g["parser_action"] = a.clone()
        }
        for field in ["origin", "baseline", "bundle"] {
            let list = g[format!("{field}s")].as_array_mut().unwrap();
            if !r[field].is_null() && !list.contains(&r[field]) {
                list.push(r[field].clone())
            }
        }
        for loc in r["locations"].as_array().into_iter().flatten() {
            let list = g["locations"].as_array_mut().unwrap();
            if list.len() < 3 && !list.contains(loc) {
                list.push(loc.clone())
            }
        }
        if let Some(pkgs) = r["locked_versions"].as_object() {
            g["locked_versions"]
                .as_object_mut()
                .unwrap()
                .extend(pkgs.clone())
        }
    }
    Ok(V::Array(groups))
}
