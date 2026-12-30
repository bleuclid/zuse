use super::*;
#[test]
fn ranking() {
    let mut call = |tool: &str, _: V| {
        Ok(match tool{
 "get_benchmarks"=>"# radix-sort\nmeasured on x86_64\n[large]\n  1. radsort `sort` 0.1.1: 8 ms\n  2. std `sort` : 10 ms",
 "search_functions"=>"radsort@0.1.1 src/lib.rs:10\n  fn sort() {}\n",
 "read_source"=>"radsort@0.1.1 (sha256 verified)\n10 fn sort() { todo!() }",
 _=>""
 }.to_owned())
    };
    let row = json!({"location":"src/lib.rs:4","operation":"radix-sort","share_pct":50});
    let p = portfolio::advise(&mut call, &row, "fn sort() {}", &[], &[]);
    let trace = retrieval::retrieve(&mut call, &row, "fn sort() {}", &[], &p, true);
    assert_eq!(p["ceiling_at_2x"], 1.333);
    assert!(s(&p["brief"]).contains("x86_64"));
    assert_eq!(trace["source"]["crate"], "radsort");
    assert_eq!(trace["source_verified"], true);
    assert_eq!(p["benchmarks"]["rows"][0]["crate"], "radsort");
}
#[test]
fn offline() {
    let p = portfolio::advise(
        &mut |_, _| Err("offline".into()),
        &json!({}),
        "items.sort_by_key(key)",
        &[],
        &[],
    );
    assert!(!arr(&p["benchmarks"]["failed"]).is_empty());
    assert!(!arr(&p["local_apis"]).is_empty());
}
#[test]
fn manifest() -> Result<()> {
    let before = "[dependencies]\na=\"1\"\nb=\"2\"";
    let after = "[dependencies]\na=\"2\"\n[workspace.dependencies]\nc=\"1\"";
    assert_eq!(
        package_changes(before, after)?,
        json!({"dependencies/a":"modified","dependencies/b":"removed","workspace/dependencies/c":"added"})
    );
    Ok(())
}
