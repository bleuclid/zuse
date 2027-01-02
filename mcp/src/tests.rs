//! Exercise the public HTTP and MCP interfaces without network access or live writes.
use super::server::{route, Storage};
use flate2::{write::GzEncoder, Compression};
use futures_executor::block_on;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    io::Write,
};
use url::Url;

#[derive(Default)]
struct Mock {
    offline: bool,
    rate_limited: bool,
    objects: RefCell<BTreeMap<String, Vec<u8>>>,
}

impl Storage for Mock {
    async fn read(&self, key: &str, offset: u64, length: u64) -> Result<Vec<u8>, ()> {
        if self.offline {
            return Err(());
        }
        let text = if key.starts_with("v1/pages/") {
            assert!(length > 0);
            r#"[["memchr","2.8.4",12,"Search bytes","MIT",0,"2.8.4",1,0,100,50]]"#
        } else {
            assert_eq!((key, offset, length), ("v1/symbols/0", 100, 50));
            "fn\tmemmem::find\tsrc/lib.rs\t10\t1\n"
        };
        let mut out = GzEncoder::new(vec![], Compression::fast());
        out.write_all(text.as_bytes()).unwrap();
        Ok(out.finish().unwrap())
    }
    fn ready(&self) -> bool {
        !self.offline
    }
    async fn allow(&self) -> Result<bool, ()> {
        Ok(!self.rate_limited)
    }
    async fn save(&self, digest: &str, data: Vec<u8>) -> Result<(), ()> {
        if self.offline {
            return Err(());
        }
        let mut objects = self.objects.borrow_mut();
        if let Some(previous) = objects.get(digest) {
            assert_eq!(previous, &data);
        } else {
            objects.insert(digest.to_owned(), data);
        }
        Ok(())
    }
}

impl Mock {
    fn request(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> (u16, Value) {
        let url = Url::parse("https://example.org")
            .unwrap()
            .join(path)
            .unwrap();
        let header = |key: &str| {
            headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| *v)
                .unwrap_or(if key == "content-type" {
                    "application/json"
                } else {
                    ""
                })
                .to_owned()
        };
        block_on(route(self, &url, method, header, body))
    }
    fn get(&self, path: &str) -> (u16, Value) {
        self.request("GET", path, &[], &[])
    }
    fn rpc(&self, path: &str, method: &str, params: Value) -> Value {
        let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
        let (status, value) = self.request("POST", path, &[], body.to_string().as_bytes());
        assert_eq!(status, 200);
        assert_eq!(value["id"], 1);
        assert_eq!(value["jsonrpc"], "2.0");
        value
    }
    fn call(&self, path: &str, name: &str, args: Value) -> Value {
        self.rpc(path, "tools/call", json!({"name":name,"arguments":args}))
    }
    fn post(&self, payload: &Value, overrides: &[(&str, &str)]) -> (u16, Value) {
        let bytes = serde_json::to_vec(payload).unwrap();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let mut headers = overrides.to_vec();
        headers.extend([
            ("Zuse-Consent", "reviewed-v1"),
            ("Zuse-Preview-SHA256", digest.as_str()),
        ]);
        self.request("POST", "/api/feedback", &headers, &bytes)
    }
}

fn text(reply: &Value) -> &str {
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap()
}

#[test]
fn tool_discovery_and_permissions() {
    let store = Mock::default();
    for (path, name, count) in [
        ("/mcp", "zuse-engine", 6),
        ("/feedback/mcp", "zuse-feedback", 2),
        ("/zuse/mcp", "zuse", 8),
    ] {
        let init = store.rpc(path, "initialize", json!({"protocolVersion":"2025-06-18"}));
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(init["result"]["serverInfo"]["name"], name);
        let list = store.rpc(path, "tools/list", json!({}));
        let tools = list["result"]["tools"].as_array().unwrap();
        let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names.len(), count);
        assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), count);
        if path == "/feedback/mcp" {
            assert_eq!(names, ["feedback_status", "submit_feedback"])
        }
        for tool in tools {
            assert_eq!(
                tool["annotations"]["readOnlyHint"],
                tool["name"] != "submit_feedback"
            );
        }
        if path != "/mcp" {
            let ready = store.call(path, "feedback_status", json!({}));
            assert_eq!(text(&ready), r#"{"ready":true}"#);
        }
    }
    for (path, name) in [
        ("/feedback/mcp", "search_crates"),
        ("/mcp", "submit_feedback"),
    ] {
        assert_eq!(store.call(path, name, json!({}))["error"]["code"], -32602);
    }
    assert_eq!(store.get("/api/submit_feedback").0, 404);
    assert_eq!(store.get("/zuse/mcp?data=bad").0, 404);
}

#[test]
fn protocol_guards() {
    let store = Mock::default();
    assert_eq!(store.get("/mcp").0, 405);
    for (key, value, status) in [
        ("origin", "https://other.test", 403),
        ("content-type", "text/plain", 415),
        ("mcp-protocol-version", "unknown", 400),
    ] {
        assert_eq!(
            store.request("POST", "/mcp", &[(key, value)], b"{}").0,
            status
        );
    }
    for (path, size) in [
        ("/mcp", 16_384),
        ("/zuse/mcp", 32_768),
        ("/feedback/mcp", 32_768),
    ] {
        assert_eq!(
            store.request("POST", path, &[], &vec![b'x'; size + 1]).0,
            413
        );
    }
    let (status, bad) = store.request("POST", "/mcp", &[], b"{");
    assert_eq!(status, 400);
    assert_eq!(bad["error"]["code"], -32700);
    let notification = br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert_eq!(
        store.request("POST", "/mcp", &[], notification),
        (202, Value::Null)
    );
}

#[test]
fn catalog_and_index() {
    let store = Mock::default();
    for path in ["/mcp", "/zuse/mcp"] {
        for (name, key) in [
            ("find_faster_alternatives", "operation"),
            ("get_benchmarks", "operation"),
            ("search_functions", "query"),
            ("list_operations", "query"),
        ] {
            assert!(text(&store.call(path, name, json!({key:"hash-map"}))).len() > 20);
        }
        let crates = store.call(path, "search_crates", json!({"query":"memchr"}));
        assert!(text(&crates).starts_with("memchr 2.8.4"));
        let symbols = store.call(
            path,
            "crate_symbols",
            json!({"crate":"memchr","query":"find"}),
        );
        assert!(text(&symbols).contains("memmem::find"));
        let none = store.call(path, "crate_symbols", json!({"crate":"other"}));
        assert_eq!(text(&none), "No indexed match.");
        for (name, args) in [
            ("search_functions", json!({"code":"x"})),
            ("list_operations", json!({"query":"hash\nmap"})),
            ("crate_symbols", json!({"crate":"../../private"})),
        ] {
            assert_eq!(store.call(path, name, args)["error"]["code"], -32602);
        }
    }
}

#[test]
fn get_directory_and_invalid_queries() {
    let mut store = Mock::default();
    let (status, dir) = store.get("/api");
    assert_eq!(status, 200);
    let tools = dir["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 6);
    for tool in tools {
        let (status, result) = store.get(tool["example"].as_str().unwrap());
        assert_eq!(status, 200, "{tool}");
        assert_eq!(result["tool"], tool["name"]);
    }
    let (_, symbols) = store.get("/api/crate_symbols?crate=memchr&query=find");
    assert!(symbols["text"].as_str().unwrap().contains("memmem::find"));
    for path in [
        "/search_crates",
        "/search_crates?query=x",
        "/crate_symbols?crate=..",
        "/search_functions?query=x&query=y",
        "/get_benchmarks?code=x",
        "/list_operations?query=%0A",
        &format!("/search_functions?query={}", "a".repeat(97)),
    ] {
        assert_eq!(store.get(&format!("/api{path}")).0, 400, "{path}");
    }
    assert_eq!(store.get("/api/missing").0, 404);
    assert_eq!(
        store.request("POST", "/api/list_operations", &[], &[]).0,
        405
    );
    store.offline = true;
    assert_eq!(store.get("/api/search_crates?query=memchr").0, 503);
}

fn payload() -> Value {
    json!({"schema":1,"architecture":"unknown","technique":"repeat","rationale":"Reuse a count",
        "final_passed":true,"final_ns":[[100,80]],"changes":[{"before":["count()"],"after":["n"]}],
        "trials":[],"resources":{"peak_bytes":[103,91]}})
}

#[test]
fn feedback_http_checks_before_storage() {
    let mut store = Mock::default();
    let p = payload();
    assert_eq!(store.get("/api/feedback").0, 405);
    for (key, value, status) in [
        ("Zuse-Consent", "", 400),
        ("Zuse-Preview-SHA256", "changed", 400),
        ("Content-Type", "text/plain", 415),
        ("Zuse-Probe", "1", 400),
    ] {
        assert_eq!(store.post(&p, &[(key, value)]).0, status);
    }
    for (field, value, status) in [
        ("raw", json!("full checklist"), 422),
        ("technique", json!("password"), 422),
        (
            "changes",
            json!([{"before":["private@example.org"],"after":[]}]),
            422,
        ),
        ("technique", json!("x".repeat(262_144)), 413),
    ] {
        let mut bad = p.clone();
        bad[field] = value;
        assert_eq!(store.post(&bad, &[]).0, status);
    }
    store.rate_limited = true;
    assert_eq!(store.post(&p, &[]).0, 429);
    let probe = store.request("POST", "/api/feedback", &[("Zuse-Probe", "1")], &[]);
    assert_eq!(probe, (200, json!({"ready":true})));
    store.rate_limited = false;
    store.offline = true;
    assert_eq!(store.post(&p, &[]).0, 503);
    assert!(store.objects.borrow().is_empty());
}

#[test]
fn submission_receipts_and_private_storage() {
    let store = Mock::default();
    let p = payload();
    let compact = p.to_string();
    let receipt = format!("{:x}", Sha256::digest(&compact));
    for _ in 0..2 {
        assert_eq!(store.post(&p, &[]), (200, json!({"receipt":receipt})));
    }
    assert_eq!(store.objects.borrow().len(), 1);
    assert_eq!(store.get(&format!("/api/feedback/{receipt}")).0, 404);

    let sha = format!("{:x}", Sha256::digest(format!("{p:#}\n")));
    let args = json!({"consent":"reviewed-v1","sha256":sha,"preview":compact});
    let mut changed = p.clone();
    changed["technique"] = json!("different");
    for path in ["/feedback/mcp", "/zuse/mcp"] {
        let before = store.objects.borrow().len();
        for (key, value) in [
            ("consent", Value::Null),
            ("consent", json!("")),
            ("raw", json!("file")),
            ("preview", json!("{")),
            ("preview", json!("x".repeat(12_289))),
            ("sha256", json!("1".repeat(64))),
            ("preview", json!(changed.to_string())),
        ] {
            let mut bad = args.clone();
            bad[key] = value;
            let reply = store.call(path, "submit_feedback", bad);
            assert_eq!(reply["result"]["isError"], true);
        }
        assert_eq!(store.objects.borrow().len(), before);
        for _ in 0..2 {
            let reply = store.call(path, "submit_feedback", args.clone());
            assert_eq!(text(&reply), json!({"receipt":sha}).to_string());
        }
        assert_eq!(store.objects.borrow().len(), 2);
        assert_eq!(store.objects.borrow()[&sha], compact.as_bytes());
    }
}
