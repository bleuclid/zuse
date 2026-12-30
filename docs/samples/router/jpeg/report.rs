use super::*;
const BUILDS: [&str; 2] = ["main", "confirm"];
const SIZES: [&str; 2] = ["regular", "tiny"];
const RUNS: [&str; 2] = ["A", "B"];

fn fresh(path: &Path) -> Result<Vec<Row>> {
    let mut data = vec![];
    for build in BUILDS {
        for size in SIZES {
            for run in RUNS {
                let raw = rows(path.join(format!("{build}-{size}-{run}.csv")))?;
                assert_eq!(raw.len(), 288);
                for g in raw.as_chunks::<3>().0 {
                    let mut row = g[0].clone();
                    let mut order = String::new();
                    for (slot, x) in g.iter().enumerate() {
                        assert_eq!(x["slot"], slot.to_string());
                        assert!(same(
                            x,
                            &g[0],
                            &["dataset", "width", "height", "jpeg_bytes", "round"]
                        ));
                        assert!(matches!(x["method"].as_str(), "image" | "rust" | "direct"));
                        order.push(x["method"].chars().next().unwrap());
                        row.insert(x["method"].clone(), x["ns"].clone());
                    }
                    for (k, v) in [
                        ("build", build),
                        ("size", size),
                        ("run", run),
                        ("order", &order),
                    ] {
                        row.insert(k.into(), v.into());
                    }
                    data.push(row);
                }
            }
        }
    }
    Ok(data)
}

pub(super) fn run(args: &[String]) -> Result<()> {
    let data = match args {
        [] => rows("rounds.csv")?,
        [dir] => fresh(Path::new(dir))?,
        _ => return Err("jpeg takes at most one replay directory".into()),
    };
    let mut groups = BTreeMap::new();
    for r in &data {
        let key = (
            r["build"].as_str(),
            r["size"].as_str(),
            r["run"].as_str(),
            r["dataset"].as_str(),
            num(r, "width"),
            num(r, "height"),
        );
        groups.entry(key).or_insert_with(Vec::new).push(r);
    }
    assert_eq!(groups.len(), 32);
    let mut totals = BTreeMap::new();
    for build in BUILDS {
        for size in SIZES {
            let dims = if size == "regular" {
                [(256, 193), (257, 193)]
            } else {
                [(1, 1), (8, 8)]
            };
            for run in RUNS {
                for field in ["tiles", "grain"] {
                    for (i, (width, height)) in dims.into_iter().enumerate() {
                        let g = &groups[&(build, size, run, field, width, height)];
                        assert_eq!(g.len(), 24);
                        let mut seen = [false; 24];
                        for r in g {
                            let round = num(r, "round") as usize;
                            assert!(!seen[round]);
                            seen[round] = true;
                            assert_eq!(num(r, "jpeg_bytes"), num(g[0], "jpeg_bytes"));
                            let idx = round
                                + i
                                + 2 * usize::from(field == "grain")
                                + 3 * usize::from(run == "B");
                            assert_eq!(
                                r["order"],
                                ["ird", "rdi", "dir", "dri", "rid", "idr"][idx % 6]
                            );
                            assert!(["image", "rust", "direct"]
                                .iter()
                                .all(|method| num(r, method) > 0));
                        }
                        let kind = if size == "tiny" { "tiny" } else { field };
                        for method in ["image", "rust"] {
                            let sample = stats(g.iter().map(|r| ratio(r, method, "direct")));
                            totals
                                .entry((kind, method))
                                .or_insert_with(Vec::new)
                                .push(sample);
                        }
                    }
                }
            }
        }
    }
    for kind in ["tiles", "grain", "tiny"] {
        for method in ["image", "rust"] {
            let samples = &totals[&(kind, method)];
            let min = samples.iter().map(|r| r.0).reduce(f64::min).unwrap();
            let max = samples.iter().map(|r| r.0).reduce(f64::max).unwrap();
            let wins: usize = samples.iter().map(|r| r.1).sum();
            println!(
                "{kind} {method} {min:.3}–{max:.3} {wins}/{}",
                24 * samples.len()
            );
        }
    }
    Ok(())
}
