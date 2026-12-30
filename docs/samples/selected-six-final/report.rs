//! Recompute each archived six-application study with a common paired bootstrap.
use super::*;
use serde_json::Value;
use std::fmt::Write;
#[path = "../selected-six-second/bootstrap.rs"]
pub(crate) mod bootstrap;
#[path = "../routed-six-initial/crossover.rs"]
mod crossover;
#[path = "../selected-six-first/selector.rs"]
mod selector;

type Rows = [[Value; 12]; 6];
const NAMES: [&str; 6] = ["alloc", "aosoa", "classic", "generics", "huffman", "webapp"];
const ROUTED: [&str; 6] = ["stock", "tuned", "disabled", "routed", "static", "forced"];
const SELECTED: [&str; 6] = ["stock", "static", "forced", "direct", "reuse", "selected"];
pub const STUDIES: [&str; 4] = [
    "routed-six-initial",
    "selected-six-first",
    "selected-six-second",
    "selected-six-final",
];

fn summarize(out: &mut String, metric: &str, rows: &[Rows], routed: bool) -> Result<()> {
    let (arms, winner) = if routed { (ROUTED, 3) } else { (SELECTED, 5) };
    let values: Vec<bootstrap::App> = rows
        .iter()
        .map(|app| {
            std::array::from_fn(|a| std::array::from_fn(|i| app[a][i][metric].as_f64().unwrap()))
        })
        .collect();
    let (points, reps) = bootstrap::compute(&values, winner);
    let interval = |j: usize, col: usize| {
        let mut v: Vec<_> = reps.iter().map(|sample| sample[j][col]).collect();
        v.sort_unstable_by(f64::total_cmp);
        format!("{:.5}–{:.5}", v[125], v[4874])
    };
    let target = arms[winner];
    writeln!(
        out,
        "{metric} vs stock {} {target} vs {} [95%] wins",
        arms.join(" "),
        arms[2]
    )?;
    for (j, name) in NAMES.into_iter().chain(["suite"]).enumerate() {
        let wins = values.get(j).map_or_else(
            || "-".into(),
            |app| {
                app[winner]
                    .iter()
                    .zip(&app[2])
                    .filter(|(x, y)| x < y)
                    .count()
                    .to_string()
            },
        );
        write!(out, "{name}")?;
        for x in &points[j][..6] {
            write!(out, " {x:.5}")?;
        }
        writeln!(out, " {:.5} {} {wins}", points[j][8], interval(j, 8))?;
    }
    if !routed {
        for (col, label) in [
            (12, "direct vs forced"),
            (13, "reuse vs direct"),
            (14, "reuse vs forced"),
        ] {
            for (j, name) in [(0, "alloc"), (6, "suite")] {
                writeln!(
                    out,
                    "{name} {label} {:.5} {}",
                    points[j][col],
                    interval(j, col)
                )?;
            }
        }
    }
    for (i, arm) in arms.iter().enumerate() {
        if i != winner {
            writeln!(
                out,
                "suite {target} vs {arm} {:.5} {}",
                points[6][6 + i],
                interval(6, 6 + i)
            )?;
        }
    }
    Ok(())
}

pub fn run(name: &str) -> Result<String> {
    if !STUDIES.contains(&name) {
        return Err(format!("choose one of {}", STUDIES.join(", ")).into());
    }
    let routed = name == STUDIES[0];
    let v2 = name != STUDIES[1];
    let root = Path::new("docs/samples").join(name);
    let mut out = String::new();
    let mut rows = Vec::new();
    for app in NAMES {
        let data = crossover::read(&root, app, routed, &mut out)?;
        if !routed {
            selector::selected(&root, app, &data, v2, &mut out)?;
        }
        rows.push(data);
    }
    for metric in ["cycles", "wall_s"] {
        summarize(&mut out, metric, &rows, routed)?;
    }
    Ok(out)
}
