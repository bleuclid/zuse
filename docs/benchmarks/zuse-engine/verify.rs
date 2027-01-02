//! Verify the fixed-cohort plot and all six final paired comparisons.
use super::*;
pub fn run() -> Result<()> {
    let times = load("timings_ns")?;
    let apps = load("applications")?;
    assert_eq!(times.len(), 2100);
    assert_eq!(apps.len(), 70);
    assert_eq!(
        apps.iter()
            .map(|r| &r["app"])
            .collect::<BTreeSet<_>>()
            .len(),
        70
    );
    let mut paired = vec![];
    for app in &apps {
        let rows: Vec<_> = times.iter().filter(|r| r["app"] == app["app"]).collect();
        let mut counts = BTreeMap::new();
        for row in &rows {
            *counts.entry(&row["input"]).or_insert(0) += 1;
            let mut order = row["order"].chars().collect::<Vec<_>>();
            order.sort();
            assert_eq!(
                order,
                "BPTX"
                    .chars()
                    .filter(|c| !row[&c.to_string()].is_empty())
                    .collect::<Vec<_>>()
            );
        }
        assert_eq!(counts.values().copied().collect::<Vec<_>>(), [10, 10, 10]);
        if app["P_ms"].is_empty() {
            assert!(rows.iter().all(|r| r["P"].is_empty()));
            continue;
        }
        for pair in ["BP", "TP", "XP", "XB", "TB", "XT"] {
            let mut values = vec![];
            for row in &rows {
                let x = row[&pair[1..]].parse::<u64>()?;
                let y = row[&pair[..1]].parse::<u64>()?;
                assert!(x > 0 && y > 0);
                values.push(x as f64 / y as f64)
            }
            assert!((median(values) - app[pair].parse::<f64>()?).abs() < 1e-10);
        }
        paired.push(app)
    }
    assert_eq!(paired.len(), 63);
    let mut seen = BTreeSet::new();
    for row in load("summary")?.iter().filter(|r| r["group"] == "all") {
        let pair = &row["pair"];
        assert!(seen.insert(pair.clone()));
        let values: Vec<_> = paired
            .iter()
            .map(|r| r[pair].parse::<f64>())
            .collect::<std::result::Result<_, _>>()?;
        let ratio = geomean(&values);
        let wins = values.iter().filter(|&&n| n > 1.).count();
        assert!((ratio - row["ratio"].parse::<f64>()?).abs() < 1e-10);
        assert_eq!(wins, row["wins"].parse::<usize>()?);
        println!("{pair} {ratio:.3}× {wins}/63");
        if pair == "XP" {
            let mean = values.iter().sum::<f64>() / 63.;
            let middle = median(values);
            assert_eq!(wins, 58);
            assert_eq!(
                format!("{ratio:.3} {mean:.3} {middle:.3}"),
                "1.307 1.423 1.161"
            );
            println!("Arithmetic mean {mean:.3}×, median {middle:.3}×");
        }
    }
    assert!(seen.contains("XP"));
    let data = rounds::curves()?;
    let cohort: BTreeSet<_> = load("rounds_ns")?
        .into_iter()
        .map(|row| row["app"].clone())
        .collect();
    let ratios: Vec<f64> = paired
        .iter()
        .filter(|row| cohort.contains(&row["app"]))
        .map(|row| row["XP"].parse())
        .collect::<std::result::Result<_, _>>()?;
    assert_eq!(ratios.len(), 61);
    let wins = ratios.iter().filter(|&&ratio| ratio > 1.).count();
    let ratio = geomean(&ratios);
    assert_eq!(wins, 56);
    assert_eq!(format!("{ratio:.3}"), "1.298");
    println!("README paired comparison {ratio:.3}× {wins}/61");
    let svg = fs::read_to_string("docs/art/rounds.svg")?;
    let doc = roxmltree::Document::parse(&svg)?;
    let canvas = doc.root_element();
    assert_eq!(canvas.attribute("width"), Some("100%"));
    assert!(
        canvas.attribute("viewBox").is_none(),
        "scale the plot, not its labels"
    );
    for label in doc.descendants().filter(|n| n.has_tag_name("text")) {
        assert_eq!(label.attribute("font-size"), Some("16"));
    }
    let labels: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| n.text())
        .collect();
    let lines: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("polyline"))
        .collect();
    assert_eq!(lines.len(), 2);
    for (i, name) in ["Plain prompting", "Zuse"].iter().enumerate() {
        let ix = labels
            .iter()
            .position(|l| l == name)
            .ok_or("missing label")?;
        assert_eq!(labels[ix + 1], format!("{:.3}×", data[10][i]));
        let points: Vec<_> = lines[i]
            .attribute("points")
            .ok_or("missing points")?
            .split_whitespace()
            .collect();
        assert_eq!(points.len(), data.len());
        for (k, point) in points.iter().enumerate() {
            let (x, y) = point.split_once(',').ok_or("invalid point")?;
            assert_eq!(x.parse::<usize>()?, 92 + k * 83);
            assert!((y.parse::<f64>()? - (244. - 218. * (data[k][i] - 1.) / 3.)).abs() < 1e-6);
        }
    }
    assert!(data[1..].iter().all(|r| r[1] > r[0] && r[2] > 1.));
    Ok(())
}
