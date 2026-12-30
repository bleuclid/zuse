//! Freeze the training winner, confirm on main, then read independent timings.
use super::*;
use profiles::{matrix, Times, MODES};
fn score(ns: &Times, mode: &str, n: usize) -> (f64, bool) {
    assert_eq!(ns["base"].len(), n);
    assert_eq!(ns[mode].len(), n);
    let v: Vec<_> = ns["base"]
        .iter()
        .zip(&ns[mode])
        .map(|(&a, &b)| {
            assert!(a > 0 && b > 0);
            a as f64 / b as f64
        })
        .collect();
    let wins = v.iter().filter(|&&x| x > 1.).count();
    let speed = median(v);
    (speed, speed >= 1.03 && wins * 4 >= 3 * n)
}
pub fn run() -> Result<()> {
    let data = matrix()?;
    let mut choices = BTreeMap::new();
    for ((name, phase), train) in &data {
        if phase != "train" {
            continue;
        }
        let (mut peak, mut choice) = (1., "base");
        for m in MODES {
            let (speed, passed) = score(train, m, 8);
            if passed && speed > peak {
                peak = speed;
                choice = m
            }
        }
        if score(&data[&(name.clone(), "main".into())], choice, 8).1 {
            choices.insert(name.clone(), choice);
        }
    }
    let mut fresh = BTreeMap::new();
    for line in fs::read_to_string("zuse-toolkit/zbuild/samples/retest.jsonl")?.lines() {
        let mut r: serde_json::Value = serde_json::from_str(line)?;
        let name = r["case"].as_str().unwrap().to_owned();
        let choice = choices[&name];
        assert!(r["checksum"].as_str().is_some_and(|v| !v.is_empty()));
        let ns: Times = serde_json::from_value(r["ns"].take())?;
        assert_eq!(ns.len(), 2);
        assert!(fresh.insert(name, score(&ns, choice, 12).0).is_none());
    }
    assert_eq!(fresh.len(), choices.len());
    for (name, phase) in data.keys() {
        if phase == "main" {
            println!(
                "{name:20} {:7} {:.5}x",
                choices.get(name).unwrap_or(&"base"),
                fresh.get(name).unwrap_or(&1.)
            );
        }
    }
    Ok(())
}
