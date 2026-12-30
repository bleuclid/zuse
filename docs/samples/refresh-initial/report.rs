//! Validation and paired medians for the original telemetry study.
use super::*;

pub(super) const ROOT: &str = "docs/samples/refresh-initial";
fn files(pattern: &str) -> Result<Vec<std::path::PathBuf>> {
    Ok(glob::glob(&format!("{ROOT}/{pattern}"))?.collect::<std::result::Result<_, _>>()?)
}
fn trials(
    folder: &str,
    key: &str,
    cases: &[&str],
    count: usize,
    seeds: usize,
) -> Result<Vec<BTreeMap<String, Vec<Row>>>> {
    let files = files(&format!("{folder}/*.csv"))?;
    assert_eq!(files.len(), seeds);
    let mut data = vec![];
    for file in files {
        let mut groups = BTreeMap::new();
        for row in csv::Reader::from_path(&file)?.deserialize::<Row>() {
            let row = row?;
            if key == "shape" {
                assert_eq!(row["seed"], file.file_stem().unwrap().to_str().unwrap());
            }
            let group = groups.entry(row[key].clone()).or_insert_with(Vec::new);
            assert_eq!(row["round"].parse::<usize>()?, group.len());
            group.push(row);
        }
        assert_eq!(groups.len(), cases.len());
        for case in cases {
            assert_eq!(groups[*case].len(), count);
        }
        data.push(groups);
    }
    Ok(data)
}
fn span(values: impl Iterator<Item = f64>) -> String {
    let (min, max) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
        (a.min(x), b.max(x))
    });
    format!("{min:.3}–{max:.3}")
}
fn time(r: &Row, k: &str) -> f64 {
    r[k].parse::<u64>().unwrap() as f64
}
fn paired(rows: &[Row], a: &str, b: &str) -> (f64, usize) {
    let ratios: Vec<_> = rows.iter().map(|r| time(r, a) / time(r, b)).collect();
    let wins = ratios.iter().filter(|&&v| v > 1.).count();
    (median(ratios), wins)
}
fn individual() -> Result<()> {
    let cases = [
        "runs", "tiny", "ascii", "unicode", "search", "small", "full",
    ];
    let data = trials("routing", "case", &cases, 24, 3)?;
    println!("Single route / vs control / wins / selected");
    for case in cases {
        let mut selected = 0;
        let mut wins = 0;
        let range = span(data.iter().map(|d| {
            let g = &d[case];
            selected += usize::from(g[0]["candidate"] == "true");
            let (speed, n) = paired(g, "base_ns", "routed_ns");
            wins += n;
            speed
        }));
        println!("{case} {range} {wins} /72 {selected} /3");
    }
    Ok(())
}
fn telemetry(folder: &str) -> Result<()> {
    let shapes = ["regular", "mixed", "shift", "random", "wide"];
    let data = trials(folder, "shape", &shapes, 30, 5)?;
    println!("{folder} adaptive vs stock / adaptive vs tuned / combined vs tuned / routes vs tuned / adaptive wins over tuned / decisions");
    for shape in shapes {
        print!("{shape}");
        let mut wins = 0;
        for (a, b) in [
            ("stock_ns", "adaptive_ns"),
            ("tuned_ns", "adaptive_ns"),
            ("tuned_ns", "combined_ns"),
            ("tuned_ns", "routes_ns"),
        ] {
            let range = span(data.iter().map(|d| {
                let (speed, n) = paired(&d[shape], a, b);
                if (a, b) == ("tuned_ns", "adaptive_ns") {
                    wins += n;
                }
                speed
            }));
            print!(" {range}");
        }
        print!(" {wins} /150");
        for d in &data {
            let r = &d[shape][0];
            let decision: String = ["sort", "utf8", "search", "decimal", "guard"]
                .map(|k| r[k].chars().next().unwrap())
                .into_iter()
                .collect();
            print!(" {decision}");
        }
        println!();
        if shape == "regular" {
            let setup = span(data.iter().map(|d| time(&d[shape][0], "setup_ns") / 1e6));
            let batches: Vec<_> = data
                .iter()
                .map(|d| {
                    let rows = &d[shape];
                    let saved = median(
                        rows.iter()
                            .map(|r| time(r, "tuned_ns") - time(r, "adaptive_ns"))
                            .collect(),
                    );
                    if saved > 0. {
                        (time(&rows[0], "setup_ns") / saved).ceil().to_string()
                    } else {
                        "None".into()
                    }
                })
                .collect();
            println!(
                "Setup ms {setup} batches to amortize ({})",
                batches.join(", ")
            );
        }
    }
    Ok(())
}
fn suite() -> Result<()> {
    let data = refresh_suite::measurements()?;
    let mut ratios: [Vec<f64>; 6] = std::array::from_fn(|_| vec![]);
    println!("Workload | wall, cycles for tuned, previous and current vs stock | current vs previous paired wins");
    for (name, app) in refresh_suite::NAMES.into_iter().zip(&data) {
        print!("{name}");
        for arm in 1..4 {
            for (i, metric) in app.iter().enumerate() {
                let speed = median(metric[0].to_vec()) / median(metric[arm].to_vec());
                ratios[(arm - 1) * 2 + i].push(speed);
                print!(" {speed:.4}");
            }
        }
        for metric in app {
            print!(
                " {}",
                metric[3]
                    .iter()
                    .zip(&metric[2])
                    .filter(|(a, b)| a < b)
                    .count()
            );
        }
        println!();
    }
    let geo = ratios.map(|v| geomean(&v));
    print!("Geomean");
    for x in geo {
        print!(" {x:.5}");
    }
    println!();
    for (i, arm) in ["tuned", "previous"].into_iter().enumerate() {
        println!(
            "current vs {arm} {:.5} {:.5}",
            geo[4] / geo[i * 2],
            geo[5] / geo[i * 2 + 1]
        );
    }
    Ok(())
}
pub fn run() -> Result<()> {
    individual()?;
    telemetry("final")?;
    if !files("linux/*.csv")?.is_empty() {
        telemetry("linux")?;
    }
    if !files("ec2/*.jsonl")?.is_empty() {
        suite()?;
    }
    Ok(())
}
