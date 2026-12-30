//! Verify the published Crate Map comparisons from paired observations.
use super::*;
use coverage::positive;
fn rows(name: &str) -> Result<Vec<Row>> {
    Ok(
        csv::Reader::from_path(format!("docs/samples/router/{name}.csv"))?
            .deserialize()
            .collect::<std::result::Result<_, _>>()?,
    )
}
fn paired<'a>(
    data: impl IntoIterator<Item = &'a Row>,
    base: &str,
    trial: &str,
    expected: usize,
) -> Result<f64> {
    let mut ids = BTreeSet::new();
    let mut ratios = vec![];
    for r in data {
        if !ids.insert((r.get("input"), &r["round"])) {
            return Err("duplicate paired sample".into());
        }
        ratios.push(positive(&r[base])? / positive(&r[trial])?);
    }
    if ratios.len() != expected {
        return Err(format!("expected {expected} samples for {trial}").into());
    }
    Ok(median(ratios))
}
fn check<'a>(catalog: &'a str, name: &str, v: &[f64], n: usize) -> &'a str {
    assert_eq!(v.len(), n);
    let result = format!(
        "{:.2}–{:.2}×",
        v.iter().copied().reduce(f64::min).unwrap(),
        v.iter().copied().reduce(f64::max).unwrap()
    );
    let pattern = format!("· {name}]");
    let mut lines = catalog.lines().filter(|s| s.contains(&pattern));
    let row = lines.next().expect("missing benchmark");
    assert!(
        lines.next().is_none() && row.contains(&result),
        "{name} {result}"
    );
    println!("{name} {result}");
    row
}
pub fn run() -> Result<()> {
    let catalog = fs::read_to_string("docs/ROUTER.md")?;
    let mut lz4 = vec![];
    for order in ["forward", "reverse"] {
        let data = rows(&format!("lz4-paired/{order}"))?;
        assert_eq!(data.len(), 96);
        for source in ["csv", "paths"] {
            for n in ["128", "4096"] {
                let case = data
                    .iter()
                    .filter(|r| r["input"] == source && r["size"] == n);
                assert_eq!(
                    case.clone().filter(|r| r["native_first"] == "true").count(),
                    12
                );
                lz4.push(paired(case, "flex_ns", "lz4_ns", 24)?);
            }
        }
    }
    check(&catalog, "Warm raw LZ4 blocks", &lz4, 8);
    let mut repeated = vec![];
    let mut unique = vec![];
    let mut first = vec![];
    let mut lines = vec![];
    let mut bstr = vec![];
    for (i, run) in [(1, "results"), (2, "repeat")] {
        let data = rows(&format!("matched-controls/read{i}"))?;
        let mut inputs = BTreeMap::new();
        for r in &data {
            *inputs.entry(&r["input"]).or_insert(0) += 1;
        }
        assert_eq!(inputs.len(), 5);
        assert!(inputs.values().all(|n| *n == 24));
        lines.push(paired(&data, "std_ns", "zio_ns", 120)?);
        bstr.push(paired(&data, "bstr_ns", "zio_ns", 120)?);
        let data = rows(&format!("matched-controls/map{i}"))?;
        for n in ["128", "4096", "65536"] {
            let target = if n == "65536" {
                &mut unique
            } else {
                &mut repeated
            };
            target.push(paired(
                data.iter().filter(|r| r["distinct"] == n),
                "std_ns",
                "hashbrown_ns",
                24,
            )?);
        }
        let data = rows(&format!("pages/{run}"))?;
        for kind in ["wide", "ties"] {
            first.push(paired(
                data.iter()
                    .filter(|r| r["offset"] == "0" && r["keys"] == kind),
                "prefix_ns",
                "itertools_ns",
                24,
            )?);
        }
    }
    let row = check(&catalog, "Warm lines, 64 KiB buffer", &lines, 2);
    for ratio in bstr {
        assert!(row.contains(&format!("{ratio:.2}× vs bstr")))
    }
    check(&catalog, "Repeated string keys", &repeated, 4);
    check(&catalog, "Repeated string keys", &unique, 2);
    check(&catalog, "First 50 of 50,000 u64 keys", &first, 4);
    for (kind, name) in [
        ("suffix", "One .rs suffix rule"),
        ("contains", "Single fixed substring"),
    ] {
        let mut v = vec![];
        for run in ["first", "second"] {
            let data = rows(&format!("literals/{run}"))?;
            for source in ["paths.txt", "held.txt"] {
                v.push(paired(
                    data.iter().filter(|r| {
                        r["case"] == kind && r["data"] == source && r["mode"] == "default"
                    }),
                    "globset_ns",
                    "direct_ns",
                    20,
                )?);
            }
        }
        check(&catalog, name, &v, 4);
    }
    for (driver, case, methods) in [
        ("io8", "line/oui/7-false", ["bstr", "std"]),
        ("map8", "string/oui/registry", ["probe", "entry"]),
        ("text8", "append/u32", ["itoa", "write"]),
    ] {
        let mut times = [vec![], vec![]];
        for order in ["forward", "reverse"] {
            for r in coverage::rows(&format!("api/{driver}-{order}"))? {
                if r[0] == *case {
                    if let Some(i) = methods.iter().position(|m| *m == &r[1]) {
                        times[i].push(positive(&r[3])?)
                    }
                }
            }
        }
        let value = times
            .map(|v| {
                assert_eq!(v.len(), 24);
                if driver == "io8" {
                    format!("{:.2} ms", median(v) / 1e6)
                } else {
                    format!("{:.0} µs", median(v) / 1000.)
                }
            })
            .join(" vs ");
        assert!(catalog.contains(&value), "{value}");
        println!("{case} {value}");
    }
    Ok(())
}
#[test]
fn rejects_duplicate_rounds_and_zero_times() {
    let mut r = Row::from([
        ("round".into(), "1".into()),
        ("base".into(), "3".into()),
        ("trial".into(), "2".into()),
    ]);
    assert!(paired([&r, &r], "base", "trial", 2).is_err());
    r.insert("trial".into(), "0".into());
    assert!(paired([&r], "base", "trial", 1).is_err());
}
