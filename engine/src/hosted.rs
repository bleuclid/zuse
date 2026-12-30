//! Resolve public leads. Only names taken from the embedded catalog go online.
use super::*;
use regex::Regex;
use std::process::Command;

pub(crate) fn candidate(row: &V) -> Option<String> {
    for (field, pattern) in [
        (
            "benchmarks",
            r"(?m)^\s*\d+\.\s+(?:tied )?([a-zA-Z0-9_-]{1,64})\s+`",
        ),
        ("functions", r"(?m)^([a-zA-Z0-9_-]{1,64})@"),
    ] {
        for m in Regex::new(pattern)
            .ok()?
            .captures_iter(row[field].as_str().unwrap_or_default())
        {
            if !matches!(&m[1], "std" | "core" | "baseline" | "custom") {
                return Some(m[1].into());
            }
        }
    }
    None
}
fn get(tool: &str, key: &str, value: &str) -> Result<String> {
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err("invalid public identifier".into());
    }
    let url = format!("https://zuse-mcp.pages.dev/api/{tool}?{key}={value}");
    let res = Command::new("curl")
        .args([
            "-q",
            "-fsS",
            "--proto",
            "=https",
            "--max-time",
            "8",
            "--max-filesize",
            "131072",
            "-H",
            "Accept: application/json",
            "-A",
            "Zuse-Engine/1.0",
            &url,
        ])
        .output()?;
    if !res.status.success() || res.stdout.len() > 131072 {
        return Err("search unavailable".into());
    }
    let msg: V = strict::parse(&res.stdout)?;
    if msg["tool"] != tool {
        return Err("unexpected tool".into());
    }
    Ok(msg["text"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("empty response")?
        .into())
}
pub fn research(query: &str, online: bool) -> Result<V> {
    resolve(query, online, get)
}
fn resolve(
    query: &str,
    online: bool,
    mut fetch: impl FnMut(&str, &str, &str) -> Result<String>,
) -> Result<V> {
    let mut result = scan::lookup(query)?;
    if result.is_null() {
        return Ok(result);
    }
    result["source"] = json!("bundled");
    if !online {
        return Ok(result);
    }
    let name = result["operation"].as_str().unwrap();
    let mut requests = vec![
        ("find_faster_alternatives", "operation", name),
        ("get_benchmarks", "operation", name),
        ("search_functions", "query", name),
    ];
    let lib = candidate(&result["entry"]);
    if let Some(s) = lib.as_deref() {
        requests.push(("crate_symbols", "crate", s));
        if s.len() >= 2 {
            requests.push(("search_crates", "query", s))
        }
    }
    let mut live = json!({});
    for (tool, key, value) in requests {
        match fetch(tool, key, value) {
            Ok(text) => live[tool] = json!(text),
            Err(_) => {
                eprintln!("Live Zuse lookup failed. Using the bundled catalog.");
                result["fallback"] = json!(true);
                return Ok(result);
            }
        }
    }
    result["live"] = live;
    result["source"] = json!("hosted");
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_only() -> Result<()> {
        for (name, online) in [("private/src.rs", true), ("hash-map", false)] {
            let r = resolve(name, online, |_, _, _| panic!("unexpected request"))?;
            assert_eq!(r.is_null(), online);
        }
        let r = resolve("hash map", true, |tool, _, val| {
            assert!(matches!(val, "hash-map" | "rustc-hash"));
            Ok(tool.into())
        })?;
        assert_eq!(r["source"], "hosted");
        assert_eq!(r["live"].as_object().unwrap().len(), 5);
        let r = resolve("hash-map", true, |_, _, _| Err("blocked".into()))?;
        assert_eq!(r["source"], "bundled");
        assert_eq!(r["fallback"], true);
        assert!(r["live"].is_null());
        Ok(())
    }
}
