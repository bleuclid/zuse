use super::*;
#[test]
fn competing_queries() {
    let mut calls = vec![];
    let data = study(
        |tool, _| {
            calls.push(tool.to_owned());
            Ok(String::new())
        },
        &json!({"queries":["old"]}),
        &json!(["[search: radix sort] [rival: bucket sort]"]),
        false,
    );
    assert_eq!(data["leads"][0]["query"], "radix sort");
    assert_eq!(data["leads"][1]["query"], "bucket sort");
    assert_eq!(calls.iter().filter(|t| *t == "get_benchmarks").count(), 2);
    assert!(calls.iter().all(|t| t != "read_source"));
}
#[test]
fn child_digest() {
    use sha2::{Digest, Sha256};
    let digest = format!("{:x}", Sha256::digest(b"ok\n"));
    let msg = b"diagnostic\nMETRICS 1 2 3 4 5 6";
    assert_eq!(
        evidence::metrics(msg, b"ok\n", &digest).unwrap(),
        Some([1, 2, 3, 4, 5, 6])
    );
    assert!(evidence::metrics(msg, b"changed\n", &digest).is_err());
    assert!(evidence::metrics(b"METRICS 0 0 3 4 5 6", b"ok\n", &digest)
        .unwrap()
        .is_none());
}
