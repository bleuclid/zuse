//! Verify published systems results using the per-run records.
use super::*;
use serde_json::Value;

const ROOT: &str = "docs/samples/selected-six-final";

fn verify_table(profile: &str, order: [&str; 4], expected: &str) -> Result<()> {
    // Each profile ran both methods twice, in opposite orders.
    let mut times = BTreeMap::<&str, BTreeMap<String, Vec<f64>>>::new();
    for (i, method) in order.into_iter().enumerate() {
        let text = fs::read_to_string(format!("{ROOT}/{profile}-{method}-{}.txt", i + 1))?;
        let mut cases = BTreeSet::new();
        for line in text.lines().filter_map(|s| s.strip_prefix("TIME ")) {
            let mut fields = line.split_whitespace();
            let name = fields.next().ok_or("missing case")?;
            let mut data = BTreeMap::new();
            for field in fields {
                let (k, v) = field.split_once('=').ok_or("invalid timing field")?;
                assert!(data.insert(k, v).is_none());
            }
            assert!(cases.insert(name));
            assert_eq!(data["bit_identical"], "2048/2048");
            assert_eq!(data["samples"], "5");
            let ns: u64 = data["ns"].parse()?;
            assert!(ns > 0);
            times
                .entry(method)
                .or_default()
                .entry(name.into())
                .or_default()
                .push(ns as f64);
        }
        assert_eq!(cases.len(), 28);
    }
    assert!(times
        .values()
        .all(|cases| cases.len() == 28 && cases.values().all(|v| v.len() == 2)));
    let ratios: Vec<_> = times["stock"]
        .iter()
        .map(|(name, values)| median(values.clone()) / median(times["table"][name].clone()))
        .collect();
    let ratio = format!("{:.3}", geomean(&ratios));
    assert_eq!(ratio, expected);
    println!("{profile} {ratio}");
    Ok(())
}

fn verify_suite(suite: &str, count: usize, expected: &[(&str, &str)]) -> Result<()> {
    let text = fs::read_to_string(format!("{ROOT}/{suite}.jsonl"))?;
    let mut digest = None;
    let mut groups = BTreeMap::<String, Vec<Value>>::new();
    for line in text.lines() {
        let row: Value = serde_json::from_str(line)?;
        let current = row["digest"].as_str().ok_or("missing digest")?;
        assert_eq!(digest.get_or_insert_with(|| current.to_owned()), current);
        assert_eq!(row["requests"], 2000);
        assert_eq!(row["errors"], 0);
        assert_eq!(row["concurrency"], if suite == "web" { 1 } else { 8 });
        assert!(row["rps"].as_f64().is_some_and(|rate| rate > 0.));
        let name = row["variant"].as_str().ok_or("missing variant")?;
        groups.entry(name.into()).or_default().push(row);
    }
    assert_eq!(groups.len(), expected.len() + 1);
    assert!(groups.values().all(|v| v.len() == count));
    for &(method, target) in expected {
        let ratios = groups[method]
            .iter()
            .zip(&groups["control"])
            .map(|(a, b)| {
                assert_eq!(a["round"], b["round"]);
                a["rps"].as_f64().unwrap() / b["rps"].as_f64().unwrap()
            })
            .collect();
        let ratio = format!("{:.3}", median(ratios));
        assert_eq!(ratio, target);
        println!("{method} {ratio}");
    }
    if suite == "async" {
        for (method, target) in [("control", "14.07"), ("async", "1.26")] {
            let mut samples = Vec::new();
            for row in &groups[method] {
                let times: Vec<f64> = serde_json::from_value(row["samples_us"].clone())?;
                samples.extend(times);
            }
            samples.sort_by(f64::total_cmp);
            assert_eq!(samples.len(), 600);
            let p99 = format!("{:.2}", samples[593] / 1000.);
            assert_eq!(p99, target);
            println!("{method} p99 ms {p99}");
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    verify_table("table", ["stock", "table", "table", "stock"], "0.978")?;
    verify_table("native", ["table", "stock", "stock", "table"], "1.025")?;
    verify_suite(
        "web",
        10,
        &[
            ("page", "1.462"),
            ("cutoff", "1.525"),
            ("report", "1.045"),
            ("quantile", "1.012"),
        ],
    )?;
    verify_suite("async", 6, &[("async", "0.984")])
}
