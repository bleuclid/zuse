//! Recompute typed JSON comparisons from the saved fresh-process samples.
use super::*;

const ROOT: &str = "docs/samples/typed";
type Series = Vec<[u64; 3]>;

fn paired(a: &[f64], b: &[f64]) -> String {
    assert_eq!(a.len(), b.len());
    let ratios: Vec<_> = a.iter().zip(b).map(|(x, y)| x / y).collect();
    let wins = ratios.iter().filter(|&&v| v > 1.).count();
    format!("{:.5}x ({wins}/{})", median(ratios), a.len())
}

fn summarize(label: &str, names: &[&str], data: &[Series], orders: usize) {
    assert_eq!(names.len(), data.len());
    let mut times = BTreeMap::new();
    print!("{label} us");
    for (&name, series) in names.iter().zip(data) {
        assert_eq!(series.len(), orders);
        let samples = series
            .iter()
            .map(|row| {
                assert!(!row.contains(&0));
                median(row.map(|v| v as f64).to_vec())
            })
            .collect::<Vec<_>>();
        print!(" {name}={:.2}", median(samples.clone()) / 1000.);
        times.insert(name, samples);
    }
    println!();
    for (base, method) in [
        ("stock", "patch"),
        ("stock", "inline"),
        ("stock", "joint"),
        ("patch", "joint"),
        ("inline", "joint"),
    ] {
        if let (Some(a), Some(b)) = (times.get(base), times.get(method)) {
            println!("  {method} vs {base} {}", paired(a, b));
        }
    }
}

fn alternatives(order: &str) -> Result<()> {
    let file = format!("control-{order}.csv");
    let mut data = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(Path::new(ROOT).join(&file))?;
    let mut samples = BTreeMap::<String, [f64; 24]>::new();
    for record in data.deserialize() {
        let (method, i, reps, ns): (String, usize, u64, u64) = record?;
        assert!((1..=24).contains(&i) && reps == 8 && ns > 0);
        let slot = &mut samples.entry(method).or_default()[i - 1];
        assert_eq!(*slot, 0.);
        *slot = ns as f64 / 8.;
    }
    assert!(samples.keys().map(String::as_str).eq([
        "joint",
        "simd_fresh",
        "simd_ready",
        "simd_reuse",
        "stock"
    ]));
    for (method, values) in &samples {
        assert!(!values.contains(&0.));
        print!("{file} {method} {:.2} us", median(values.to_vec()) / 1000.);
        if method != "joint" {
            let ratios: Vec<_> = values
                .iter()
                .zip(samples["joint"])
                .map(|(x, y)| x / y)
                .collect();
            let wins = ratios.iter().filter(|&&v| v > 1.).count();
            print!(" joint vs control {:.4}x {wins} wins", median(ratios));
        }
        println!();
    }
    Ok(())
}

fn holdout() -> Result<()> {
    let mut data = csv::Reader::from_path(format!("{ROOT}/holdout.csv"))?;
    let mut groups = BTreeMap::<(String, String), [[f64; 16]; 2]>::new();
    for record in data.deserialize() {
        let (run, name, i, first, stock, patch): (String, String, usize, String, u64, u64) =
            record?;
        assert!(matches!(run.as_str(), "A" | "B" | "C" | "D") && i < 16 && stock > 0 && patch > 0);
        let reverse = matches!(run.as_str(), "B" | "D");
        assert_eq!(first, ["stock", "patched"][(i % 2) ^ usize::from(reverse)]);
        let pair = groups.entry((run, name)).or_default();
        assert_eq!(pair[0][i], 0.);
        pair[0][i] = stock as f64;
        pair[1][i] = patch as f64;
    }
    let inputs = |r: &str| {
        groups
            .keys()
            .filter(|(run, _)| run == r)
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(inputs("A").len(), 9);
    assert_eq!(inputs("A"), inputs("B"));
    for r in ["C", "D"] {
        assert_eq!(inputs(r), ["integer-array"]);
    }
    for ((run, name), [a, b]) in groups {
        assert!(!a.contains(&0.));
        println!("holdout {run} {name} {}", paired(&a, &b));
    }
    Ok(())
}

fn sample(r: &Row) -> Result<f64> {
    assert!(r["warmup"].parse::<u64>()? > 0);
    let values = (1..=5)
        .map(|i| r[&format!("n{i}")].parse::<u64>().map(|x| x as f64))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    assert!(!values.contains(&0.));
    Ok(median(values) / 8.)
}

fn feature() -> Result<()> {
    let mut runs = [[[0.; 24]; 2]; 2];
    let mut data = csv::Reader::from_path(format!("{ROOT}/feature.csv"))?;
    assert_eq!(data.headers()?.len(), 10);
    for item in data.deserialize::<Row>() {
        let r = item?;
        let run = match r["run"].as_str() {
            "A" => 0,
            "B" => 1,
            _ => return Err("unknown feature run".into()),
        };
        let i: usize = r["pair"].parse()?;
        let first = (i % 2) ^ run;
        let names = ["stock", "candidate"];
        assert!(i < 24 && r["first"] == names[first]);
        let row = &mut runs[run];
        let slot = if row[first][i] == 0. {
            first
        } else {
            1 - first
        };
        assert!(r["method"] == names[slot] && row[slot][i] == 0.);
        row[slot][i] = sample(&r)?;
    }
    for (name, [a, b]) in ["A", "B"].into_iter().zip(runs) {
        assert!(!a.contains(&0.) && !b.contains(&0.));
        println!("zjson-parse {name} {}", paired(&a, &b));
    }
    Ok(())
}

// Decode a lexicographic permutation using the number of remaining arrangements.
fn permutation(mut i: usize) -> [usize; 4] {
    let mut variants = vec![0, 1, 2, 3];
    [6, 2, 1, 1].map(|stride| {
        let index = i / stride;
        i %= stride;
        variants.remove(index)
    })
}

fn integer_arrays() -> Result<()> {
    let variants = ["stock", "scanner", "patched", "feature"];
    let mut groups = BTreeMap::<(String, String), [[f64; 24]; 4]>::new();
    let mut data = csv::Reader::from_path(format!("{ROOT}/integer-arrays.csv"))?;
    assert_eq!(data.headers()?.len(), 11);
    for item in data.deserialize::<Row>() {
        let r = item?;
        let i: usize = r["round"].parse()?;
        let pos: usize = r["position"].parse()?;
        assert!(i < 24 && pos < 4);
        let run = &r["run"];
        let index = permutation(if run == "A" { i } else { 23 - i })[pos];
        assert_eq!(r["variant"], variants[index]);
        let slot = &mut groups
            .entry((run.clone(), r["application"].clone()))
            .or_default()[index][i];
        assert_eq!(*slot, 0.);
        *slot = sample(&r)?;
    }
    assert_eq!(groups.len(), 4);
    for ((run, app), values) in groups {
        assert!(matches!(run.as_str(), "A" | "B") && matches!(app.as_str(), "multi" | "numeric"));
        assert!(values.iter().all(|series| !series.contains(&0.)));
        for i in 1..4 {
            println!(
                "integer arrays {run} {app} {} {}",
                variants[i],
                paired(&values[0], &values[i])
            );
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    integer_arrays()?;
    feature()?;
    holdout()?;
    let names = ["stock", "patch", "joint"];
    let old: [[Series; 2]; 7] = serde_json::from_slice(&fs::read(format!("{ROOT}/replay.json"))?)?;
    for (i, data) in old.iter().enumerate() {
        summarize(&format!("original-{i}"), &names[..2], data, 6);
    }
    let trials: [[Series; 3]; 3] =
        serde_json::from_slice(&fs::read(format!("{ROOT}/candidate.json"))?)?;
    let mut pooled: [Series; 3] = Default::default();
    for (i, data) in trials.into_iter().enumerate() {
        summarize(&format!("matched-{}", i + 1), &names, &data, 6);
        for (all, rows) in pooled.iter_mut().zip(data) {
            all.extend(rows);
        }
    }
    summarize("matched-pooled", &names, &pooled, 18);
    let profiles: BTreeMap<String, [BTreeMap<String, Series>; 2]> =
        serde_json::from_slice(&fs::read(format!("{ROOT}/independent.json"))?)?;
    let keys = ["stock", "patch", "inline", "joint"];
    for (profile, runs) in profiles {
        for (i, mut run) in runs.into_iter().enumerate() {
            assert_eq!(run.len(), keys.len());
            let ordered = keys.map(|k| run.remove(k).expect("missing independent method"));
            summarize(&format!("{profile}-{i}"), &keys, &ordered, 24);
        }
    }
    for order in ["A", "B"] {
        alternatives(order)?;
    }
    let controls: Vec<BTreeMap<String, [Series; 3]>> =
        serde_json::from_slice(&fs::read(format!("{ROOT}/controls.json"))?)?;
    for batch in controls {
        let mut cases = batch.into_iter().collect::<Vec<_>>();
        // Preserve the original benchmark input order for published report diffs.
        cases.sort_by_key(|(name, _)| {
            [
                "issue-compact",
                "issue-tabs",
                "issue-wide",
                "meta-npm-react",
                "meta-npm-typescript",
                "dom-gh-issues",
                "dom-twitter",
                "dom-canada",
                "dom-citm_catalog",
            ]
            .iter()
            .position(|&key| key == name)
            .unwrap_or(usize::MAX)
        });
        for (name, trial) in cases {
            summarize(&name, &names, &trial, 6);
        }
    }
    Ok(())
}
