use super::*;
pub fn entries() -> &'static V {
    static DATA: std::sync::OnceLock<V> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../mcp/catalog.json")).expect("bundled catalog")
    })
}
pub fn offline(tool: &str, args: V) -> Result<String> {
    let q = args.get("operation").unwrap_or(&args["query"]);
    let entry = scan::lookup(s(q))?;
    let row = &entry["entry"];
    Ok(match tool {
        "list_operations" => entries()
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n"),
        "get_benchmarks" => s(&row["benchmarks"]).into(),
        "find_faster_alternatives" => s(&row["alternatives"]).into(),
        "search_functions" => {
            let body = s(&row["functions"]);
            if let Some(name) = args["crate"].as_str() {
                let header = Regex::new(r"^[\w.-]+@")?;
                let mut keep = false;
                body.split_inclusive('\n')
                    .filter(|line| {
                        if header.is_match(line) {
                            keep = line.starts_with(&format!("{name}@"))
                        }
                        keep
                    })
                    .collect()
            } else {
                body.into()
            }
        }
        _ => String::new(),
    })
}
pub fn brief(hit: &V) -> String {
    let message = |name: &str, backup: &str, n| {
        clip(
            hit["live"][name]
                .as_str()
                .unwrap_or_else(|| s(&hit["entry"][backup])),
            n,
        )
    };
    format!(
        "Public leads for {}. Verify locally.\n{}\n{}\n{}",
        s(&hit["operation"]),
        message("find_faster_alternatives", "alternatives", 1200),
        message("search_functions", "functions", 650),
        clip(s(&hit["live"]["crate_symbols"]), 480)
    )
}
pub fn local(argv: &[String], folder: &Path, timeout: u64, tool: &str, args: V) -> Result<String> {
    let mut cmd = Command::new(argv.first().ok_or("missing MCP command")?);
    cmd.args(&argv[1..]).arg("serve").current_dir(folder);
    let messages = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"zuse","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":tool,"arguments":args}}),
    ];
    let wire = messages
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<String>();
    for line in child(&mut cmd, wire.into_bytes(), timeout)?
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
    {
        let reply: V = strict::parse(line)?;
        if reply["id"] == 2 && reply["result"]["isError"] != true {
            return Ok(reply["result"]["content"][0]["text"]
                .as_str()
                .ok_or("missing MCP text")?
                .into());
        }
    }
    Err("MCP lookup failed".into())
}
