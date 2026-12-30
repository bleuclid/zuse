//! Matched allocation, scheduling and memory observations.
use super::*;
pub type Arms = BTreeMap<String, Row>;
pub type Groups = BTreeMap<(u64, String), BTreeMap<u64, Arms>>;
pub fn num(r: &Row, k: &str) -> u64 {
    r[k].parse().unwrap()
}
pub fn digest(seed: u64, depth: u64, rotate: bool) -> u64 {
    let sizes = [1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288];
    (0..40960)
        .map(|i| {
            let phase = if rotate { i / (4 * depth) } else { 0 };
            let n = sizes[(((i * 5 + seed) ^ (i / 8 + phase)) & 7) as usize];
            (i + 1) * (n + 1) * (1 + (i * 127 + seed) % 255)
        })
        .sum()
}
pub fn order(a: &Arms, k: &str) -> Vec<String> {
    assert!(a.keys().map(String::as_str).eq(["mi", "system", "za"]));
    let mut keys: Vec<_> = a.keys().cloned().collect();
    keys.sort_by_key(|s| num(&a[s], k));
    assert!(keys
        .windows(2)
        .all(|w| num(&a[&w[0]], k) != num(&a[&w[1]], k)));
    keys
}
pub fn ratio(a: &Arms, b: &str, t: &str, k: &str) -> f64 {
    num(&a[b], k) as f64 / num(&a[t], k) as f64
}
pub fn stats(v: &[f64]) -> (String, usize) {
    (
        decimal(median(v.to_vec()), 4),
        v.iter().filter(|x| **x > 1.).count(),
    )
}
fn compare(names: &[&str], n: usize) -> Result<()> {
    let mut cases = Vec::new();
    let mut samples: BTreeMap<_, BTreeMap<String, Vec<[f64; 2]>>> = BTreeMap::new();
    for name in names {
        for row in csv::ReaderBuilder::new()
            .has_headers(false)
            .from_path(format!("docs/samples/{name}"))?
            .records()
        {
            let r = row?;
            let ns = coverage::positive(&r[2])?;
            assert!(r.len() == 6 && &r[4] == "11" && coverage::positive(&r[3])? <= ns);
            if !samples.contains_key(&r[0]) {
                cases.push(r[0].to_string());
            }
            samples
                .entry(r[0].to_owned())
                .or_default()
                .entry(r[1].to_owned())
                .or_default()
                .push([ns, r[5].parse()?]);
        }
    }
    assert_eq!(cases.len(), 9);
    println!("{}", format!("{names:?}").replace('"', "'"));
    for base in ["mimalloc", "system"] {
        if base == "system" && n == 8 {
            continue;
        }
        let mut speeds = vec![];
        for name in &cases {
            let arms = &samples[name];
            assert!(arms.values().all(|v| v.len() == n));
            let (a, b) = (&arms[base], &arms["allocx"]);
            let v: Vec<_> = a.iter().zip(b).map(|(x, y)| x[0] / y[0]).collect();
            speeds.push(median(v.clone()));
            let (speed, wins) = stats(&v);
            print!("{base} {name} {speed} {wins}");
            for (i, scale, d) in [(0, 1e6, 3), (1, 1024., 2)] {
                for arm in [a, b] {
                    print!(
                        " {}",
                        decimal(median(arm.iter().map(|x| x[i]).collect()) / scale, d)
                    );
                }
            }
            println!();
        }
        println!("geomean {base} {}", decimal(geomean(&speeds), 4));
    }
    Ok(())
}
fn pacing(prefix: &str, expected: &[(u64, u64)]) -> Result<()> {
    let mut groups: BTreeMap<_, BTreeMap<_, Arms>> = BTreeMap::new();
    for label in ["A", "B"] {
        for row in csv::Reader::from_path(format!("docs/samples/{prefix}-{label}.csv"))?
            .deserialize::<Row>()
        {
            let r = row?;
            assert_eq!(r["schedule"], label);
            let group = groups
                .entry((num(&r, "workers"), num(&r, "depth")))
                .or_default();
            assert!(group
                .entry((label, num(&r, "seed")))
                .or_default()
                .insert(r["allocator"].clone(), r)
                .is_none());
        }
    }
    assert!(groups.keys().eq(expected));
    println!("{prefix}");
    for (key, batches) in groups {
        assert_eq!(batches.len(), 6);
        let mut orders = BTreeSet::new();
        for ((_, seed), a) in &batches {
            orders.insert(order(a, "order"));
            let r = &a["za"];
            let rounds = num(r, "rounds");
            assert_eq!(num(r, "digest"), digest(*seed, key.1, false));
            assert_eq!(num(r, "total"), 330301440);
            assert_eq!(rounds * key.0 * key.1, 40960);
            assert_eq!(num(r, "queued") * rounds, 330301440);
            for k in ["queued", "total", "digest", "rounds"] {
                assert!(a.values().all(|x| x[k] == r[k]));
            }
        }
        assert_eq!(orders.len(), 6);
        for k in ["active", "elapsed"] {
            for base in ["mi", "system"] {
                let mut v: Vec<_> = batches.values().map(|a| ratio(a, base, "za", k)).collect();
                v.sort_by(f64::total_cmp);
                let (s, w) = stats(&v);
                println!(
                    "{key:?} {k} vs {base} {s} range {} {} wins {w}",
                    decimal(v[0], 3),
                    decimal(v[5], 3)
                );
            }
        }
        for arm in ["za", "mi", "system"] {
            let m = |k: &str| median(batches.values().map(|a| num(&a[arm], k) as f64).collect());
            println!(
                "{key:?} {arm} idle/joined KiB {:?} {:?}",
                m("idle"),
                m("joined")
            );
        }
    }
    Ok(())
}
pub fn run() -> Result<()> {
    compare(&["v3-pairs.csv", "v3-back.csv"], 8)?;
    compare(&["allocator-three.csv"], 6)?;
    pacing("pace", &[(4, 32), (4, 512), (8, 256)])?;
    pacing("steady", &[(4, 512)])
}
