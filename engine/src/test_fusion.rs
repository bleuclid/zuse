use super::*;
fn example() -> V {
    json!({"champion":"a","config":{"agents":3,"fusion":true},"history":[],"profile":{"cycle":1,"bottlenecks":[{"id":"hot","share_pct":100,"registry":{"candidates":[{"name":"fresh","version":"1.2.3"}]}}]}})
}
#[test]
fn siblings() {
    let mut state = example();
    let mut tasks = propose(&state).unwrap()["assignments"].clone();
    assert_eq!(
        rows(&tasks).iter().map(|t| &t["lane"]).collect::<Vec<_>>(),
        ["algorithm", "library", "native"]
    );
    assert_eq!(tasks[1]["crate"], "fresh");
    for (i, (decision, gain)) in [("champion", 2.), ("qualified", 1.4), ("failed", 3.)]
        .into_iter()
        .enumerate()
    {
        let t = &mut tasks[i];
        t["decision"] = json!(decision);
        t["gain"] = json!(gain);
        t["parent"] = json!("a");
        t["id"] = json!(format!("a{}", i + 1));
    }
    state["history"] = json!([{"experiments":tasks}]);
    state["champion"] = json!("b");
    let task = propose(&state).unwrap()["assignments"][0].clone();
    assert_eq!(task["lane"], "combine");
    assert_eq!(task["sources"], json!(["a2"]));
    let tmp = tempfile::tempdir().unwrap();
    fs::write(
        tmp.path().join("a2.patch"),
        "+++ b/src/main.rs\n+let i=3;\ndiff --git next\n+++ b/notes.txt\n+private\n",
    )
    .unwrap();
    assert_eq!(
        excerpts(tmp.path(), &state, &task["sources"]).unwrap()[0]["untrusted_rust"],
        "let i=3;"
    );
}
#[test]
fn continuation() {
    let mut s = example();
    s["history"] = json!([{"experiments":[{"id":"c1-e1","target":"hot","method":"try rewrite","decision":"rejected","gain":0.97,"parent":"a","commit":"b","vs_parent":{"train":{},"validation":{}}}]}]);
    let tasks = propose(&s).unwrap()["assignments"].clone();
    assert_eq!(tasks[0]["explore_from"], "c1-e1");
    assert!(tasks[1]["explore_from"].is_null());
    for (k, v) in [
        ("gain", json!(0.85)),
        ("depth", json!(2)),
        ("parent", json!("old")),
    ] {
        let mut bad = s.clone();
        bad["history"][0]["experiments"][0][k] = v;
        assert!(rows(&propose(&bad).unwrap()["assignments"])
            .iter()
            .all(|j| j["explore_from"].is_null()));
    }
}
#[test]
fn first_cycle() {
    let mut s = example();
    s["config"]["cycles"] = json!(2);
    let jobs = propose(&s).unwrap()["assignments"].clone();
    assert_eq!(rows(&jobs).len(), 1);
    assert_eq!(jobs[0]["lane"], "algorithm");
    s["champion"] = json!("b");
    s["history"] = json!([{"experiments":jobs}]);
    let next = propose(&s).unwrap();
    assert_eq!(next["champion"], "b");
    assert_eq!(rows(&next["assignments"]).len(), 3);
}
