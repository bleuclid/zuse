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
const VERSION: &str = "2025-06-18";
const ENDPOINT: &str = "https://zuse-mcp.pages.dev/zuse/mcp";

// The hosted server is stateless and returns JSON for calls and 202 for notifications.
fn post(body: &V) -> Result<V> {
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
            "Accept: application/json, text/event-stream",
            "-H",
            "Content-Type: application/json",
            "-H",
            &format!("MCP-Protocol-Version: {VERSION}"),
            "-A",
            "Zuse-Engine/1.0",
            "--data-binary",
            &body.to_string(),
            ENDPOINT,
        ])
        .output()?;
    if !res.status.success() || res.stdout.len() > 131072 {
        return Err("search unavailable".into());
    }
    if !body["id"].is_null() {
        return Ok(strict::parse(&res.stdout)?);
    }
    if !res.stdout.is_empty() {
        return Err("unexpected notification response".into());
    }
    Ok(V::Null)
}

fn rpc(send: &mut impl FnMut(&V) -> Result<V>, id: u32, method: &str, params: V) -> Result<V> {
    let mut reply = send(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))?;
    if reply["jsonrpc"] != "2.0"
        || reply["id"] != id
        || reply.get("error").is_some()
        || !reply["result"].is_object()
    {
        return Err("invalid MCP reply".into());
    }
    Ok(reply["result"].take())
}

pub fn research(query: &str, online: bool) -> Result<V> {
    session(query, online, post)
}

fn session(query: &str, online: bool, mut send: impl FnMut(&V) -> Result<V>) -> Result<V> {
    let mut id = 1;
    resolve(query, online, |tool, key, value| {
        if value.is_empty()
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        {
            return Err("invalid public identifier".into());
        }
        if id == 1 {
            let init = rpc(
                &mut send,
                id,
                "initialize",
                json!({"protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"zuse-engine","version":env!("CARGO_PKG_VERSION")}}),
            )?;
            if init["protocolVersion"] != VERSION
                || init["serverInfo"]["name"] != "zuse"
                || !init["capabilities"]["tools"].is_object()
            {
                return Err("unexpected MCP server".into());
            }
            send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))?;
        }
        id += 1;
        let result = rpc(
            &mut send,
            id,
            "tools/call",
            json!({"name":tool,"arguments":{(key):value}}),
        )?;
        let item = &result["content"][0];
        if result["isError"] == true || item["type"] != "text" {
            return Err("MCP search failed".into());
        }
        Ok(item["text"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or("empty response")?
            .into())
    })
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
    fn hosted_handshake_and_errors() -> Result<()> {
        for failure in ["none", "id", "tool"] {
            let mut sequence = Vec::new();
            let r = session("hash map", true, |body| {
                let method = body["method"].as_str().unwrap();
                sequence.push(method.to_owned());
                let mut id = body["id"].clone();
                let result = match method {
                    "initialize" => {
                        json!({"protocolVersion":VERSION,"serverInfo":{"name":"zuse"},"capabilities":{"tools":{}}})
                    }
                    "notifications/initialized" => {
                        assert!(body.get("id").is_none());
                        return Ok(V::Null);
                    }
                    "tools/call" => {
                        if sequence.len() == 3 {
                            assert_eq!(
                                body["params"],
                                json!({"name":"find_faster_alternatives","arguments":{"operation":"hash-map"}})
                            );
                        }
                        if failure == "id" {
                            id = json!(99)
                        }
                        json!({"isError":failure=="tool","content":[{"type":"text","text":"data"}]})
                    }
                    _ => panic!("unexpected request"),
                };
                Ok(json!({"jsonrpc":"2.0","id":id,"result":result}))
            })?;
            assert_eq!(&sequence[..2], ["initialize", "notifications/initialized"]);
            assert_eq!(sequence.len(), if failure == "none" { 7 } else { 3 });
            assert_eq!(
                r["source"],
                if failure == "none" {
                    "hosted"
                } else {
                    "bundled"
                }
            );
        }
        Ok(())
    }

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
