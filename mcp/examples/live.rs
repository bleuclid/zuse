//! Opt-in integration test using only fixed, public identifiers.
//! This never invokes submit_feedback.
use regex::Regex;
use serde_json::{json, Value};
use std::{env, error::Error, process::Command};
use url::Url;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PROTOCOL: &str = "2025-11-25";

fn request(endpoint: &Url, message: Option<Value>, expected: &str) -> Result<Value> {
    let mut curl = Command::new("curl");
    curl.args([
        "-q",
        "--silent",
        "--show-error",
        "--max-time",
        "15",
        "--write-out",
        "\n%{http_code}",
    ]);
    if let Some(body) = message {
        curl.args([
            "-H",
            "Content-Type: application/json",
            "-H",
            "Accept: application/json, text/event-stream",
        ])
        .arg("-H")
        .arg(format!("MCP-Protocol-Version: {PROTOCOL}"))
        .arg("--data-binary")
        .arg(body.to_string());
    }
    let output = curl.arg(endpoint.as_str()).output()?;
    if !output.status.success() {
        return Err(format!("curl failed for {endpoint} ({})", output.status).into());
    }
    let response = String::from_utf8(output.stdout)?;
    let (body, status) = response.rsplit_once('\n').ok_or("missing HTTP status")?;
    if status != expected {
        return Err(format!("{endpoint} returned HTTP {status}, expected {expected}").into());
    }
    if expected == "202" {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(body)?)
}

struct Client {
    endpoint: Url,
    id: u32,
}

impl Client {
    fn rpc(&mut self, method: &str, params: Value) -> Result<Value> {
        let mut msg = json!({"jsonrpc":"2.0","method":method,"params":params});
        if method == "notifications/initialized" {
            return request(&self.endpoint, Some(msg), "202");
        }
        self.id += 1;
        msg["id"] = self.id.into();
        let response = request(&self.endpoint, Some(msg), "200")?;
        assert_eq!(response["id"], self.id);
        assert!(response["error"].is_null(), "{method} returned an error");
        Ok(response["result"].clone())
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<String> {
        let result = self.rpc("tools/call", json!({"name":name,"arguments":args}))?;
        assert!(
            !result["isError"].as_bool().unwrap_or(false),
            "{name} failed"
        );
        Ok(result["content"][0]["text"]
            .as_str()
            .ok_or("missing tool text")?
            .to_owned())
    }
}

fn main() -> Result<()> {
    let combined = env::args().any(|a| a == "--combined");
    let base = Url::parse("https://zuse-mcp.pages.dev")?;
    let mut client = Client {
        endpoint: base.join(if combined { "/zuse/mcp" } else { "/mcp" })?,
        id: 0,
    };
    let init = client.rpc(
        "initialize",
        json!({
            "protocolVersion":PROTOCOL,
            "clientInfo":{"name":"zuse-check","version":"1"},
            "capabilities":{}
        }),
    )?;
    assert_eq!(
        init["serverInfo"]["name"],
        if combined { "zuse" } else { "zuse-engine" }
    );
    client.rpc("notifications/initialized", json!({}))?;
    let list = client.rpc("tools/list", json!({}))?;
    let tools = list["tools"].as_array().ok_or("missing tool list")?;
    assert_eq!(tools.len(), if combined { 8 } else { 6 });
    if combined {
        let writes: Vec<_> = tools
            .iter()
            .filter(|tool| tool["annotations"]["readOnlyHint"] != true)
            .map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(writes, [Some("submit_feedback")]);
        let status = client.call("feedback_status", &json!({}))?;
        assert_eq!(
            serde_json::from_str::<Value>(&status)?,
            json!({"ready":true})
        );
    }
    for (name, args, pattern) in [
        ("list_operations", json!({}), "hash-map"),
        (
            "get_benchmarks",
            json!({"operation":"hash-map"}),
            "measured on",
        ),
        (
            "find_faster_alternatives",
            json!({"operation":"integer-parsing"}),
            "(?i)baseline",
        ),
        ("search_functions", json!({"query":"hash-map"}), r"\.rs:"),
        ("search_crates", json!({"query":"memchr"}), "(?i)^memchr "),
        (
            "crate_symbols",
            json!({"crate":"memchr","query":"memmem"}),
            "(?i)memmem",
        ),
        (
            "crate_symbols",
            json!({"crate":"bevy_ecs"}),
            "3347 indexed symbols",
        ),
        (
            "crate_symbols",
            json!({"crate":"axum","query":"router"}),
            "(?i)router",
        ),
        (
            "crate_symbols",
            json!({"crate":"unicode-segmentation","query":"graphemes"}),
            "(?i)graphemes",
        ),
    ] {
        let text = client.call(name, &args)?;
        assert!(
            Regex::new(pattern)?.is_match(&text),
            "{name} did not match {pattern:?}"
        );
        let mut api = base.join(&format!("/api/{name}"))?;
        for (key, value) in args.as_object().unwrap() {
            api.query_pairs_mut()
                .append_pair(key, value.as_str().unwrap());
        }
        assert_eq!(
            request(&api, None, "200")?,
            json!({"tool":name,"text":text})
        );
        println!("{name} {}", text.lines().next().unwrap_or_default());
    }
    Ok(())
}
