//! Local, read-only transport for the four bundled operation tools.
//! No HTTP, registry, or feedback capability is advertised on this transport.
use super::*;
use std::io::{self, BufRead, Read, Write};

const TOOLS: [(&str, &str, &str); 4] = [
    (
        "list_operations",
        "query",
        "List Rust operation IDs and titles. Optional keyword.",
    ),
    (
        "find_faster_alternatives",
        "operation",
        "Look up candidates. Verify locally.",
    ),
    (
        "get_benchmarks",
        "operation",
        "Get x86_64 measurements by operation.",
    ),
    (
        "search_functions",
        "query",
        "Find selected public signatures in the local snapshot.",
    ),
];
const MAX: u64 = 16384;
fn tools() -> Vec<V> {
    TOOLS.iter().map(|(name,key,description)|json!({
 "name":name,"description":description,"annotations":{"readOnlyHint":true,"openWorldHint":false},
 "inputSchema":{"type":"object","properties":{(*key):{"type":"string","minLength":1,"maxLength":96}},
 "required":if *name=="list_operations"{vec![]}else{vec![key]},"additionalProperties":false}
 })).collect()
}
fn search(rows: &V, tool: &str, key: &str) -> String {
    let q = key
        .trim()
        .to_lowercase()
        .split([' ', '_', '-'])
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let op = q.replace(' ', "-");
    let mut matches = vec![];
    if let Some(row) = rows.get(&op) {
        matches.push((op.as_str(), row))
    } else {
        for (name, row) in rows.as_object().unwrap() {
            if name.replace('-', " ").contains(&q)
                || std::iter::once(&row["title"])
                    .chain(row["aliases"].as_array().into_iter().flatten())
                    .any(|v| v.as_str().is_some_and(|s| s.to_lowercase().contains(&q)))
            {
                matches.push((name.as_str(), row))
            }
        }
    }
    match tool {
        "list_operations" => matches
            .iter()
            .map(|(n, r)| format!("{n} — {}", r["title"].as_str().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n"),
        "search_functions" => matches
            .iter()
            .take(3)
            .filter_map(|(_, r)| r["functions"].as_str().filter(|s| !s.is_empty()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ if matches.len() == 1 => matches[0].1[if tool == "get_benchmarks" {
            "benchmarks"
        } else {
            "alternatives"
        }]
        .as_str()
        .unwrap_or_default()
        .into(),
        _ => String::new(),
    }
}
fn dispatch(rows: &V, msg: &V) -> Option<V> {
    let id = &msg["id"];
    let err = |code: i32, message: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}))
    };
    if msg["jsonrpc"] != "2.0"
        || !msg["method"].is_string()
        || !(id.is_string() || id.is_number() || id.is_null())
    {
        return err(-32600, "Invalid request");
    }
    msg.get("id")?;
    let p = &msg["params"];
    let result = match msg["method"].as_str()? {
        "initialize" => {
            let protocols = ["2025-11-25", "2025-06-18", "2025-03-26"];
            let protocol = p["protocolVersion"]
                .as_str()
                .filter(|s| protocols.contains(s))
                .unwrap_or(protocols[0]);
            json!({"protocolVersion":protocol,"capabilities":{"tools":{}},"serverInfo":{"name":"zuse-local","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":tools()}),
        "tools/call" => {
            let Some(&(tool, key, _)) = TOOLS.iter().find(|(name, _, _)| p["name"] == *name) else {
                return err(-32602, "Unknown tool");
            };
            let blank = json!({});
            let args = p.get("arguments").unwrap_or(&blank);
            let valid = args.as_object().is_some_and(|a| a.keys().all(|k| k == key));
            let query = args[key].as_str().unwrap_or("");
            if !valid
                || query.encode_utf16().count() > 96
                || (query.trim().is_empty()
                    && (args.get(key).is_some() || tool != "list_operations"))
            {
                return err(-32602, "Provide one public operation name");
            }
            let text = search(rows, tool, query);
            let empty = text.is_empty();
            json!({"content":[{"type":"text","text":if empty{"No unique result. Use list_operations for supported IDs."}else{&text}}],"isError":empty})
        }
        _ => return err(-32601, "Unknown method"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve() -> Result<()> {
    let rows: V = serde_json::from_str(include_str!("../../mcp/catalog.json"))?;
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    loop {
        let mut buf = vec![];
        if input.by_ref().take(MAX + 1).read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let reply = if buf.len() as u64 > MAX {
            if buf.last() != Some(&b'\n') {
                input.skip_until(b'\n')?;
            }
            Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"Request too large"}}),
            )
        } else {
            match strict::parse(&buf) {
                Ok(msg) => dispatch(&rows, &msg),
                Err(_) => Some(
                    json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
                ),
            }
        };
        if let Some(value) = reply {
            writeln!(out, "{value}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[test]
fn local_protocol() {
    let rows: V = serde_json::from_str(include_str!("../../mcp/catalog.json")).unwrap();
    let mut msg = json!({"jsonrpc":"2.0","method":"tools/list"});
    assert!(dispatch(&rows, &msg).is_none());
    msg["id"] = json!(9);
    let list = dispatch(&rows, &msg).unwrap();
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 4);
    msg["method"] = json!("tools/call");
    msg["params"] =
        json!({"name":"get_benchmarks","arguments":{"operation":"multi-pattern-search"}});
    let result = dispatch(&rows, &msg).unwrap();
    assert_eq!(
        result["result"]["content"][0]["text"],
        rows["multi-pattern-search"]["benchmarks"]
    );
    msg["params"]["arguments"]["source"] = json!("private");
    assert_eq!(dispatch(&rows, &msg).unwrap()["error"]["code"], -32602);
    msg["params"]["name"] = json!("submit_feedback");
    assert_eq!(dispatch(&rows, &msg).unwrap()["error"]["code"], -32602);
}
