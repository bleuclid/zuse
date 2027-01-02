//! Local, read-only transport for the four bundled operation tools.
//! No HTTP, registry, or feedback capability is advertised on this transport.
use super::*;
#[path = "../../mcp/src/catalog.rs"]
mod catalog;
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
            let protocols = catalog::VERSIONS;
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
            let query = match args.get(key) {
                Some(V::String(term)) if valid && catalog::valid_term(term) => term.as_str(),
                None if valid && tool == "list_operations" => "",
                _ => return err(-32602, "Provide one public operation name"),
            };
            let text = catalog::search(rows, tool, query);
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

#[test]
fn local_and_hosted_catalog_contract() {
    let hosted: Vec<V> = serde_json::from_str(include_str!("../../mcp/tools.json")).unwrap();
    for tool in tools() {
        let remote = hosted.iter().find(|t| t["name"] == tool["name"]).unwrap();
        assert_eq!(tool["inputSchema"], remote["inputSchema"]);
        assert_eq!(tool["annotations"], remote["annotations"]);
    }
    let rows = research::catalog::entries();
    for (op, row) in rows.as_object().unwrap() {
        assert!(catalog::valid_term(op));
        for (tool, field) in [
            ("get_benchmarks", "benchmarks"),
            ("find_faster_alternatives", "alternatives"),
            ("search_functions", "functions"),
        ] {
            assert_eq!(catalog::search(rows, tool, op), row[field], "{op}");
        }
    }
    for query in [
        json!("hash\nmap"),
        json!("hash\tmap"),
        json!("a".repeat(97)),
        json!(null),
        json!(42),
    ] {
        let msg = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"list_operations","arguments":{"query":query}}});
        assert_eq!(dispatch(rows, &msg).unwrap()["error"]["code"], -32602);
    }
}
