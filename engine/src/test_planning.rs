use super::*;
fn example() -> V {
    json!({"champion":"a","config":{"agents":1},"profile":{"cycle":2,"bottlenecks":[{"id":"hot","share_pct":80,"portfolio":{"suggested":"rewrite","alternatives":["change layout"]}}]},"history":[{"experiments":[{"id":"c1-e1","target":"hot","parent":"a","commit":"b","decision":"rejected","gain":0.95,"vs_parent":{"train":{},"validation":{}},"method":"rewrite"}]}]})
}
#[test]
fn continuation() {
    let mut state = example();
    let p = propose(&state).unwrap();
    assert_eq!(p["champion"], "a");
    assert_eq!(p["assignments"][0]["explore_from"], "c1-e1");
    for (k, v) in [
        ("depth", json!(2)),
        ("parent", json!("old")),
        ("gain", json!(0.89)),
        ("decision", json!("blocked")),
    ] {
        let mut bad = state.clone();
        bad["history"][0]["experiments"][0][k] = v;
        assert!(propose(&bad).unwrap()["assignments"][0]["explore_from"].is_null());
    }
    state["config"]["proposal_limit"] = json!(1);
    assert!(propose(&state).unwrap()["stop"].is_string());
}
#[test]
fn serial_boundary() {
    let mut s = example();
    s["config"]["serial_cycles"] = json!(5);
    s["profile"]["cycle"] = json!(5);
    let p = propose(&s).unwrap();
    let method = p["assignments"][0]["method"].as_str().unwrap();
    assert!(method.contains("single-threaded") && !method.contains("coarse parallelism"));
    s["profile"]["cycle"] = json!(6);
    assert!(propose(&s).unwrap()["assignments"][0]["method"]
        .as_str()
        .unwrap()
        .contains("now allowed"));
    for code in [
        "std::thread::scope(|s| {})",
        "v.par_iter()",
        "use rayon::prelude::*;",
    ] {
        assert!(check(5, 5, code, &[]).is_err());
        check(6, 5, code, &[]).unwrap();
        check(1, 0, code, &[]).unwrap();
    }
    assert!(check(5, 5, "", &["rayon-core".into()]).is_err());
}
#[test]
fn staged_worker() {
    let mut s = example();
    s["config"]["serial_cycles"] = json!(5);
    for key in ["zuse-engine", "fusion", "portfolio"] {
        s["config"]["planner"] = json!(key);
        assert!(propose(&s).unwrap()["assignments"][0]["method"]
            .as_str()
            .unwrap()
            .contains("single-threaded"));
    }
    assert!(check(1, 5, "fn main(){std::thread::spawn(|| {});}", &[])
        .unwrap_err()
        .to_string()
        .contains("Serial phase"));
}
#[test]
fn saved_planner_name() {
    let mut s = example();
    let default = propose(&s).unwrap();
    s["config"]["planner"] = json!("explorer");
    assert_eq!(default, propose(&s).unwrap());
}
#[test]
fn defaults_and_cap() {
    let mut s = example();
    s["history"] = json!([]);
    s["config"] = json!({"agents":3,"proposal_limit":1});
    let mut jobs = propose(&s).unwrap()["assignments"].clone();
    assert_eq!(rows(&jobs).len(), 1);
    assert!(jobs[0]["method"]
        .as_str()
        .unwrap()
        .contains("whole-application"));
    jobs[0]["id"] = json!("c1-e1");
    s["history"] = jobs;
    assert!(propose(&s).unwrap()["stop"].is_string());
}
