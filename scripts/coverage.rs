//! Recompute the supplemental benchmarks from both execution orders.
use super::*;
type Samples = BTreeMap<String, Vec<(usize, f64)>>;

pub fn rows(name: &str) -> Result<Vec<csv::StringRecord>> {
    let file = format!("docs/samples/coverage/{name}.csv");
    Ok(csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(file)?
        .records()
        .collect::<std::result::Result<_, _>>()?)
}
pub fn positive(s: &str) -> Result<f64> {
    let n = s.parse::<u64>()?;
    if n == 0 {
        return Err("nonpositive sample".into());
    }
    Ok(n as f64)
}
fn report(label: &str, samples: Samples, count: usize, start: usize) {
    assert_eq!(samples.len(), count, "{label}");
    for (key, mut values) in samples {
        values.sort_by_key(|x| x.0);
        assert!(values.iter().map(|x| x.0).eq(start..start + 12), "{key}");
        println!(
            "{label} {key} {:.4}",
            median(values.into_iter().map(|x| x.1).collect())
        );
    }
}
fn apis() -> Result<()> {
    let mut times: BTreeMap<_, Vec<f64>> = BTreeMap::new();
    let mut cases = BTreeSet::new();
    let mut drivers = BTreeSet::new();
    for file in glob::glob("docs/samples/coverage/api/*.csv")? {
        let path = file?;
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let (driver, order) = stem.split_once('-').ok_or("missing order")?;
        assert!(matches!(order, "forward" | "reverse"));
        drivers.insert(driver.to_owned());
    }
    assert_eq!(drivers.len(), 12);
    for driver in &drivers {
        let mut forward = BTreeSet::new();
        for order in ["forward", "reverse"] {
            let mut seen = BTreeSet::new();
            for r in rows(&format!("api/{driver}-{order}"))? {
                assert_eq!(r.len(), 4);
                assert!(seen.insert((r[0].to_owned(), r[1].to_owned(), r[2].parse::<usize>()?)));
                cases.insert((driver, r[0].to_owned()));
                times
                    .entry((driver, r[0].to_owned(), r[1].to_owned()))
                    .or_default()
                    .push(positive(&r[3])?);
            }
            if order == "forward" {
                forward = seen
            } else {
                assert_eq!(forward, seen)
            }
        }
    }
    assert_eq!(cases.len(), 246);
    assert_eq!(times.values().map(Vec::len).sum::<usize>(), 28388);
    for ((driver, case, method), v) in times {
        let n = v.len();
        println!(
            "{driver} {case} {method} {:.3} us {n} samples",
            median(v) / 1000.
        );
    }
    Ok(())
}
pub fn run() -> Result<()> {
    for (prefix, count) in [("", 80), ("extra-", 24)] {
        for order in ["A", "B"] {
            let tag = format!("{prefix}{order}");
            let mut s = Samples::new();
            for r in rows(&tag)? {
                assert_eq!(r.len(), 5);
                positive(&r[2])?;
                s.entry(r[0].into())
                    .or_default()
                    .push((r[1].parse()?, positive(&r[3])? / positive(&r[4])?));
            }
            report(&format!("{tag} control/patch"), s, count, 0);
        }
    }
    for seed in ["17723", "83129"] {
        let mut s = Samples::new();
        for r in rows(&format!("near-{seed}"))? {
            assert_eq!(r.len(), 7);
            positive(&r[3])?;
            for (name, i) in [("std", 4), ("mirror", 5)] {
                s.entry(format!("{}/{}/{name}", &r[0], &r[1]))
                    .or_default()
                    .push((r[2].parse()?, positive(&r[i])? / positive(&r[6])?));
            }
        }
        report(&format!("{seed} control/hook"), s, 98, 2);
        for mode in ["allocx", "guarded"] {
            let mut s = Samples::new();
            for r in rows(&format!("{mode}-{seed}"))? {
                assert_eq!(r.len(), 4);
                s.entry(r[0].into())
                    .or_default()
                    .push((r[1].parse()?, positive(&r[3])? / positive(&r[2])?));
            }
            report(&format!("{mode} {seed} ns/call"), s, 7, 1);
        }
    }
    apis()
}
