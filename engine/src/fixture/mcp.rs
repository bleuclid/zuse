//! Local MCP peer for testing the three-message stdin protocol.
use std::io::{self, BufRead};

pub fn mock_mcp() {
    let messages: Vec<_> = io::stdin()
        .lock()
        .lines()
        .collect::<io::Result<_>>()
        .expect("read MCP input");
    assert_eq!(messages.len(), 3);
    assert!(messages[0].contains(r#""method":"initialize""#));
    assert!(messages[1].contains(r#""method":"notifications/initialized""#));
    assert!(messages[2].contains(r#""method":"tools/call""#));
    assert!(messages[2].contains(r#""name":"find_similar_code""#));
    assert!(messages[2].contains(r#""code":"fn private_function() {}""#));
    let initialized = r#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
    let result =
        r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"sample"}]}}"#;
    println!("{initialized}\n{result}");
}
