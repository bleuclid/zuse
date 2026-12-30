//! External supervisor for the two-stage Rust demo.
use serde_json::{json, Value};
pub fn plan() -> Result<(), Box<dyn std::error::Error>> {
    let brief: Value = serde_json::from_reader(std::io::stdin())?;
    let p = &brief["profile"];
    let id = &p["bottlenecks"][0]["id"];
    let method = match id.as_str() {
        Some("highest") => "linear maximum",
        Some("middle") => "partition at the middle",
        _ => return Err("unexpected target".into()),
    };
    let result = if brief["history"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["target"] == *id)
    {
        json!({"stop":"no untried method"})
    } else {
        json!({"cycle":p["cycle"],"champion":brief["champion"],"assignments":[{"target":id,"method":method}]})
    };
    println!("{result}");
    Ok(())
}
