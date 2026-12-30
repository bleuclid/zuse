use super::*;
#[test]
fn gate() {
    let case = |gain: f64, wins: usize, n: usize| json!({"ratio":gain,"wins":wins,"timings":vec![V::Null;n]});
    let good = case(1.03, 8, 10);
    for weak in [case(1.02, 8, 10), case(1.03, 7, 10), case(1.03, 8, 3)] {
        assert!(!qualifies(&json!([good, weak])))
    }
    assert!(qualifies(&json!([good, good])));
    assert!(!qualifies(&json!([good])));
}
#[test]
fn select_stable_finalist() {
    let fake = |name: &str, phase: &str, n: usize| -> Result<V> {
        assert_ne!(phase, "final");
        let gain = match (name, phase) {
            ("bad", _) => return Err("mismatch".into()),
            ("fragile", "validation") => 0.97,
            ("fragile", _) => 1.15,
            _ => 1.08,
        };
        Ok(json!({"timings":vec![V::Null;n],"ratio":gain,"wins":n}))
    };
    assert_eq!(
        select(&["fragile".into(), "bad".into(), "stable".into()], fake)["choice"],
        "stable"
    );
    assert_eq!(select(&["bad".into()], fake)["choice"], "default");
    assert_eq!(candidates(false), [None]);
}
