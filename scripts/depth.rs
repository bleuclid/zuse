use super::{allocators::*, *};
pub fn run() -> Result<()> {
    for (folder, depths) in [
        ("depth", &[32, 40, 64, 80, 128, 256][..]),
        ("depth/boundary", &[64, 80][..]),
    ] {
        println!("{}", folder.split('/').next_back().unwrap());
        let mut groups = Groups::new();
        for path in glob::glob(&format!("docs/samples/{folder}/*.csv"))? {
            for row in csv::Reader::from_path(path?)?.deserialize::<Row>() {
                let r = row?;
                let (d, seed) = (num(&r, "depth"), num(&r, "seed"));
                assert!(depths.contains(&d) && matches!(r["mode"].as_str(), "paced" | "unpaced"));
                assert_eq!(num(&r, "workers"), 4);
                assert_eq!(num(&r, "queued"), d * 4 * 8064);
                assert_eq!(num(&r, "total"), 330301440);
                assert_eq!(num(&r, "rounds") * num(&r, "queued"), 330301440);
                let a = groups
                    .entry((d, r["mode"].clone()))
                    .or_default()
                    .entry(seed)
                    .or_default();
                assert!(a.insert(r["alloc"].clone(), r).is_none());
            }
        }
        assert_eq!(groups.len(), depths.len() * 2);
        for ((d, mode), trials) in &groups {
            assert_eq!(trials.len(), 6);
            let mut orders = BTreeSet::new();
            for (seed, a) in trials {
                orders.insert(order(a, "pos"));
                let expected = digest(*seed, *d, false);
                for r in a.values() {
                    assert_eq!(num(r, "digest"), expected);
                    assert_eq!(
                        r["cpus"],
                        groups[&(*d, "unpaced".into())][seed]["za"]["cpus"]
                    );
                    if folder.ends_with("boundary") {
                        assert_eq!(
                            r["cpus"],
                            groups[&(64, "unpaced".into())][seed]["za"]["cpus"]
                        );
                    }
                }
            }
            assert_eq!(orders.len(), 6);
            for base in ["mi", "system"] {
                let (s, w) = stats(
                    &trials
                        .values()
                        .map(|a| ratio(a, base, "za", "elapsed"))
                        .collect::<Vec<_>>(),
                );
                println!("{d} {mode} {base} {s} wins {w}");
            }
            print!("idle KiB");
            for arm in ["za", "mi", "system"] {
                print!(
                    " {:?}",
                    median(
                        trials
                            .values()
                            .map(|a| num(&a[arm], "idle") as f64)
                            .collect()
                    )
                );
            }
            println!();
        }
    }
    Ok(())
}
