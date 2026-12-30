//! Recalculate suite ratios and verify recorded HTTP response digests.
use super::*;
use serde_json::Value as V;

fn read(name: &str) -> Result<V> {
    Ok(serde_json::from_slice(&fs::read(format!(
        "docs/samples/{name}"
    ))?)?)
}
fn lines(name: &str, count: usize) -> Result<Vec<V>> {
    let data = fs::read_to_string(format!("docs/samples/{name}"))?;
    let v: Vec<V> = data
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    assert_eq!(v.len(), count);
    Ok(v)
}
fn number(v: &V) -> f64 {
    v.as_f64().expect("numeric observation")
}
fn arm(rows: &V, key: &str, n: usize, http: bool) -> f64 {
    let samples = rows.as_array().unwrap();
    assert_eq!(samples.len(), n);
    if http {
        assert!(samples.iter().all(|s| s["requests"] == 2000))
    }
    median(samples.iter().map(|s| number(&s[key])).collect())
}
fn show(name: &str, row: [f64; 3], digits: usize) {
    println!("{name} {}", row.map(|r| decimal(r, digits)).join(" "));
}
fn suite(name: &str, n: usize, labels: &str) -> Result<()> {
    let data = read(name)?;
    let cases = data["runs"].as_object().unwrap();
    assert!(cases
        .keys()
        .map(String::as_str)
        .eq(["alloc", "aosoa", "classic", "generics", "huffman", "webapp"]));
    println!("{name} {labels}");
    for metric in ["cycles", "wall_s", "instructions"] {
        let mut ratios = vec![];
        // The later harness wrote cases in execution order instead of alphabetical order.
        let order = if matches!(
            name,
            "run2.json" | "run3.json" | "runpie.json" | "runpie2.json"
        ) {
            ["alloc", "aosoa", "classic", "generics", "huffman", "webapp"]
        } else {
            ["alloc", "generics", "aosoa", "huffman", "classic", "webapp"]
        };
        for case in order {
            let arms = &cases[case];
            let [b, i, c] =
                ["base", "inc", "cand"].map(|k| arm(&arms[k], metric, n, case == "webapp"));
            let row = [b / i, b / c, i / c];
            ratios.push(row);
            if metric == "cycles" {
                show(case, row, 5)
            }
        }
        show(
            metric,
            [0, 1, 2].map(|j| geomean(&ratios.iter().map(|r| r[j]).collect::<Vec<_>>())),
            5,
        );
    }
    Ok(())
}
fn group<'a>(all: &'a V, key: &str) -> [&'a V; 4] {
    std::array::from_fn(|i| {
        let run = &all[format!("{key}-{i}")];
        let mut arms = run.as_object().unwrap().values();
        let digest = arms.next().unwrap()["digest"].as_str().unwrap();
        assert!(arms.all(|a| a["digest"] == digest));
        run
    })
}
fn throughput(batch: &[V], requests: u64) -> BTreeMap<&str, f64> {
    let mut speeds = BTreeMap::new();
    let seed = batch[0]["seed"].as_u64().unwrap();
    let digest = batch[0]["digest"].as_str().unwrap();
    for r in batch {
        assert!(r["seed"] == seed && r["digest"] == digest);
        assert!(r["errors"] == 0 && r["requests"] == requests);
        let speed = number(&r["rps"]);
        assert!(speed > 0.);
        assert!(speeds
            .insert(r["variant"].as_str().unwrap(), speed)
            .is_none());
    }
    speeds
}
fn seeds(rows: &[V]) -> usize {
    rows.iter()
        .map(|r| r["seed"].as_u64().unwrap())
        .collect::<BTreeSet<_>>()
        .len()
}
fn http(
    label: &str,
    n: usize,
    candidate: &str,
    prefix: &str,
    arms: [&str; 4],
    cost_order: [&str; 4],
) -> Result<()> {
    let rows = lines(&format!("{label}-http.jsonl"), n)?;
    println!("{label} HTTP, median paired throughput ratios");
    for block in rows.chunks(18) {
        assert_eq!(seeds(block), 6);
        let mix = block[0]["mix"].as_str().unwrap();
        let c = block[0]["c"].as_u64().unwrap();
        assert!(block.iter().all(|r| r["mix"] == mix && r["c"] == c));
        let mut pairs: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
        for batch in block.chunks(3) {
            let speeds = throughput(batch, 1400);
            let winner = speeds[candidate];
            assert!(speeds.contains_key("web-expert"));
            for (name, rps) in speeds {
                if name != candidate {
                    pairs.entry(name).or_default().push(winner / rps);
                }
            }
        }
        assert_eq!(pairs.len(), 2);
        let summary = pairs
            .into_iter()
            .map(|(k, v)| {
                assert_eq!(v.len(), 6);
                assert!(
                    k == "web-expert"
                        || if label == "numeric" {
                            k == "web-hybrid"
                        } else {
                            matches!(k, "web-grouped" | "web-inplace")
                        }
                );
                format!("'{k}': {}", decimal(median(v), 4))
            })
            .collect::<Vec<_>>();
        println!("{mix} {c} {{{}}}", summary.join(", "));
    }
    let cost = read(&format!("{label}-cost.json"))?;
    assert_eq!(cost.as_object().unwrap().len(), 4);
    for key in cost_order {
        let rows = cost[key].as_array().unwrap();
        assert_eq!(rows.len(), 32);
        let [time, rss] = [0, 1].map(|i| median(rows.iter().map(|r| number(&r[i])).collect()));
        println!("{key} median startup ms, RSS KiB {time:?} {rss:?}");
    }
    let tails = read(&format!("{label}-tails.json"))?;
    for lane in 0..3 {
        let runs = group(&tails, &format!("{prefix}-{lane}"));
        for key in arms {
            let fields = ["p50", "p95", "p99", "mean"].map(|m| {
                format!(
                    "{:.0}",
                    median(runs.iter().map(|r| number(&r[key][m])).collect()) / 1000.
                )
            });
            println!(
                "{lane} {key} median p50/p95/p99/mean us {}",
                fields.join(" ")
            );
        }
    }
    Ok(())
}
pub fn run() -> Result<()> {
    for (name, n, labels) in [
        ("run2.json", 9, "build combined incremental"),
        ("run3.json", 9, "build combined incremental"),
        ("runpie.json", 6, "combined PIE relative"),
        ("runpie2.json", 6, "combined PIE relative"),
        (
            "selector-pie-0.json",
            12,
            "selector static selector PIE relative",
        ),
        (
            "selector-pie-1.json",
            12,
            "selector static selector PIE relative",
        ),
        ("tuned.json", 12, "hand-tuned combined relative"),
        ("cat.json", 12, "hand-tuned compact relative"),
        ("layout.json", 12, "matched layout compact relative"),
        ("hyb.json", 12, "hybrid numeric relative"),
        ("num.json", 12, "hand-tuned numeric relative"),
    ] {
        suite(name, n, labels)?;
    }
    http(
        "catalog",
        144,
        "web-compact",
        "tails",
        ["stock", "web-expert", "web-grouped", "web-compact"],
        ["web-expert", "web-inplace", "web-compact", "web-grouped"],
    )?;
    http(
        "numeric",
        72,
        "web-numeric",
        "retry",
        ["web-expert", "web-compact", "web-hybrid", "web-numeric"],
        ["web-expert", "web-inplace", "web-hybrid", "web-numeric"],
    )?;
    for name in ["compare-reuse.json", "compare-reuseB.json"] {
        let data = read(name)?;
        let arms = &data["webapp"];
        assert_eq!(arms.as_object().unwrap().len(), 3);
        let [a, b, c] = ["full", "expert", "inplace"].map(|k| arm(&arms[k], "cycles", 12, true));
        println!(
            "{name} reuse vs original, reuse vs tuned {} {}",
            decimal(a / c, 5),
            decimal(b / c, 5)
        );
    }
    for c in [1, 4, 8] {
        let rows = lines(&format!("requests-{c}.jsonl"), 36)?;
        assert_eq!(seeds(&rows), 12);
        assert!(rows.iter().all(|r| r["concurrency"] == c));
        let samples = rows
            .chunks(3)
            .map(|batch| {
                let speeds = throughput(batch, 2000);
                assert!(speeds.contains_key("tuned"));
                speeds["merged"] / speeds["stock"]
            })
            .collect();
        println!(
            "HTTP concurrency {c} paired median vs stock {}",
            decimal(median(samples), 4)
        );
    }
    let cases = read("numeric-depth.json")?;
    assert_eq!(cases.as_object().unwrap().len(), 24);
    for kind in ["price", "stock", "text", "general", "rare", "categorical"] {
        let records = group(&cases, &format!("stress-{kind}"));
        for m in ["mean", "p99"] {
            let ratios = ["web-expert", "web-inplace", "web-hybrid"].map(|k| {
                median(
                    records
                        .iter()
                        .map(|r| number(&r[k][m]) / number(&r["web-numeric"][m]))
                        .collect(),
                )
            });
            show(
                &format!("{kind} {m} numeric vs expert/in-place/hybrid"),
                ratios,
                3,
            );
        }
    }
    Ok(())
}
