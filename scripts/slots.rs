use super::{allocators::*, *};
pub fn run() -> Result<()> {
    for stage in ["primary", "confirm", "paced", "calibration"] {
        let calibration = stage == "calibration";
        let pattern = if calibration {
            "calibration.csv".into()
        } else {
            format!("{stage}-?.csv")
        };
        let mut groups = Groups::new();
        let mut digests = BTreeMap::new();
        let mut count = 0;
        for path in glob::glob(&format!("docs/samples/slots/{pattern}"))? {
            count += 1;
            for row in csv::Reader::from_path(path?)?.deserialize::<Row>() {
                let r = row?;
                let seed = num(&r, "seed");
                let depth = r.get("depth").map_or(Ok(80), |s| s.parse())?;
                let mode = r.get("pattern").map_or("fixed", String::as_str);
                let expected = digests
                    .entry((seed, depth, mode == "rotate"))
                    .or_insert_with(|| digest(seed, depth, mode == "rotate"));
                assert_eq!(num(&r, "digest"), *expected);
                if !calibration {
                    assert_eq!(r["stage"], stage);
                    assert_eq!(num(&r, "total"), 330301440);
                    assert_eq!(num(&r, "queued"), depth * 4 * 8064);
                    assert_eq!(num(&r, "evict"), 0);
                    if r["label"].ends_with("-reuse") {
                        assert_eq!(num(&r, "after8"), 0)
                    } else {
                        assert_eq!(num(&r, "grows"), 40960)
                    }
                }
                let a = groups
                    .entry((depth, mode.into()))
                    .or_default()
                    .entry(seed)
                    .or_default();
                assert!(a.insert(r["label"].clone(), r).is_none());
            }
        }
        assert_eq!(count, if calibration { 1 } else { 3 });
        assert_eq!(
            groups.len(),
            match stage {
                "calibration" => 1,
                "paced" => 2,
                _ => 4,
            }
        );
        for ((d, m), trials) in groups {
            assert_eq!(trials.len(), 6);
            let tags = trials.values().next().unwrap();
            assert_eq!(tags.len(), 6);
            for a in trials.values() {
                assert!(a.keys().eq(tags.keys()));
                assert_eq!(
                    a.values()
                        .map(|v| &v["cpus"])
                        .collect::<BTreeSet<_>>()
                        .len(),
                    1
                );
            }
            for tag in tags.keys() {
                assert!(trials
                    .values()
                    .map(|a| num(&a[tag], "pos"))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .eq(0..6))
            }
            let report = |t: &str, b: &str| {
                let (s, w) = stats(
                    &trials
                        .values()
                        .map(|a| ratio(a, b, t, "wall"))
                        .collect::<Vec<_>>(),
                );
                println!("{s} {w}");
            };
            for p in if calibration {
                ["legacy", "slots"]
            } else {
                ["drop", "reuse"]
            } {
                for b in ["mi", "system"] {
                    print!("{stage} ({d}, '{m}') {p} {b} ");
                    report(&format!("za-{p}"), &format!("{b}-{p}"));
                }
            }
            if !calibration {
                print!("System reuse vs fresh ");
                report("system-reuse", "system-drop");
            }
        }
    }
    Ok(())
}
