//! Recreate the build-profile scorecard from the recorded nanosecond samples.
use super::*;
pub type Times = BTreeMap<String, Vec<u64>>;
pub type Matrix = BTreeMap<(String, String), Times>;
pub const MODES: [&str; 3] = ["single", "thin", "fat"];
pub fn matrix() -> Result<Matrix> {
    let mut data = Matrix::new();
    for line in fs::read_to_string("zuse-toolkit/zbuild/samples/profiles.jsonl")?.lines() {
        let mut row: serde_json::Value = serde_json::from_str(line)?;
        let key = (
            row["case"].as_str().unwrap().to_owned(),
            row["phase"].as_str().unwrap().to_owned(),
        );
        let ns: Times = serde_json::from_value(row["ns"].take())?;
        assert!(ns.values().all(|v| v.len() == 8 && !v.contains(&0)));
        assert!(data.insert(key, ns).is_none());
    }
    assert_eq!(data.len(), 48);
    for (name, _) in data.keys() {
        for phase in ["main", "train"] {
            assert!(data.contains_key(&(name.clone(), phase.into())))
        }
    }
    Ok(data)
}
pub fn run(check: bool) -> Result<()> {
    let data = matrix()?;
    let mut out = csv::Writer::from_writer(vec![]);
    out.write_record(["workload", "input", "baseline_ms", "single", "thin", "fat"])?;
    let mut scores: BTreeMap<_, Vec<f64>> = BTreeMap::new();
    for ((case, phase), ns) in &data {
        let time = |k: &str| median(ns[k].iter().map(|&n| n as f64).collect());
        let base = time("base");
        let mut record = vec![case.clone(), phase.clone(), decimal(base / 1e6, 4)];
        for m in MODES {
            let ratio = base / time(m);
            scores.entry((phase.as_str(), m)).or_default().push(ratio);
            record.push(decimal(ratio, 4));
        }
        out.write_record(record)?;
    }
    let bytes = out.into_inner()?;
    let path = "zuse-toolkit/zbuild/profile-matrix.csv";
    if check {
        assert_eq!(fs::read(path)?, bytes)
    } else {
        fs::write(path, bytes)?
    }
    for phase in ["main", "train"] {
        for m in MODES {
            let v = &scores[&(phase, m)];
            println!(
                "{phase} {m} mean {:.4} min {:.4} max {:.4}",
                geomean(v),
                v.iter().copied().reduce(f64::min).unwrap(),
                v.iter().copied().reduce(f64::max).unwrap()
            );
        }
    }
    Ok(())
}
