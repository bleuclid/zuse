//! Recompute paired speedups from the dashboard, algorithm, and routing trials.
use super::*;
use std::path::PathBuf;

#[path = "../phase-three/report.rs"]
mod phase_three;
#[path = "../phase-two/report.rs"]
mod phase_two;
#[path = "../routing/report.rs"]
mod routing;
#[path = "../phase-three/utf8/report.rs"]
mod utf8;

fn files(dir: &Path, numeric: bool) -> Result<Vec<PathBuf>> {
    let mut paths = vec![];
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "csv")
            && (!numeric || seed(&path)?.starts_with(|c: char| c.is_ascii_digit()))
        {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Err(format!("missing CSV measurements in {}", dir.display()).into());
    }
    paths.sort();
    Ok(paths)
}

fn seed(path: &Path) -> Result<&str> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "invalid CSV filename".into())
}

/// Preserve first appearance of each case in the recorded benchmark.
fn groups<K: Eq>(
    data: &mut csv::Reader<fs::File>,
    key: impl Fn(&Row) -> Result<K>,
    expected: usize,
) -> Result<Vec<(K, Vec<Row>)>> {
    let mut cases: Vec<(K, Vec<Row>)> = vec![];
    for row in data.deserialize::<Row>() {
        let row = row?;
        let k = key(&row)?;
        if let Some((_, rows)) = cases.iter_mut().find(|(id, _)| id == &k) {
            rows.push(row);
        } else {
            cases.push((k, vec![row]));
        }
    }
    if cases.len() != expected {
        return Err(format!("expected {expected} cases, found {}", cases.len()).into());
    }
    Ok(cases)
}

fn time(value: &str) -> Result<f64> {
    let ns = value.parse::<u64>()?;
    if ns == 0 {
        return Err("zero timing".into());
    }
    Ok(ns as f64)
}

fn paired(rows: &[Row], base: &str, trial: &str) -> Result<(f64, usize)> {
    let mut values = vec![];
    for r in rows {
        values.push(time(&r[base])? / time(&r[trial])?);
    }
    let wins = values.iter().filter(|&&v| v > 1.).count();
    Ok((median(values), wins))
}

fn rounds(rows: &[Row], start: usize, count: usize) -> Result<()> {
    let mut indices = rows
        .iter()
        .map(|row| row["round"].parse::<usize>())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    indices.sort_unstable();
    if indices.into_iter().ne(start..start + count) {
        return Err("duplicate or missing round".into());
    }
    Ok(())
}

fn dashboard(path: &Path, second: bool) -> Result<()> {
    let mut data = csv::Reader::from_path(path)?;
    let key = |r: &Row| -> Result<String> {
        let rows = r["rows"].parse::<usize>()?;
        let keys = r["keys"].parse::<usize>()?;
        Ok(if second {
            format!("{rows} {keys} {}", r["shape"])
        } else {
            format!("{rows} {keys}")
        })
    };
    let (controls, trial, count) = if second {
        (["stock_ns", "phase1_ns", "tuned_ns"], "phase2_ns", 14)
    } else {
        (["stock_ns", "existing_ns", "tuned_ns"], "combined_ns", 8)
    };
    for (id, rows) in groups(&mut data, key, count)? {
        rounds(&rows, 0, 24)?;
        let mut columns = vec![seed(path)?.to_owned(), id];
        let mut wins = vec![];
        for control in controls {
            let (ratio, n) = paired(&rows, control, trial)?;
            columns.push(format!("{ratio:.3}"));
            if second {
                wins.push(n.to_string());
            }
        }
        columns.extend(wins);
        println!("{}", columns.join(" "));
    }
    Ok(())
}

pub fn run(name: &str, paths: Vec<String>) -> Result<()> {
    let dir = Path::new("docs/samples").join(name);
    let mut paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    match name {
        "phase-three" if paths.len()<=1 => return phase_three::run(paths.first().unwrap_or(&dir)),
        "phase-two" | "phase-three/utf8" => {}
        "combined" | "routing" if paths.is_empty()=>{}
        _=>return Err("expected combined, phase-two [CSVs], phase-three [DIR], phase-three/utf8 [CSVs] or routing".into()),
    }
    if paths.is_empty() {
        paths = files(&dir, matches!(name, "phase-three/utf8" | "routing"))?;
    }
    match name {
        "combined" => {
            println!("seed rows keys stock existing tuned");
            for path in paths {
                dashboard(&path, false)?;
            }
            Ok(())
        }
        "phase-two" => phase_two::run(&paths),
        "phase-three/utf8" => utf8::run(&paths),
        "routing" => routing::run(&paths),
        _ => unreachable!(),
    }
}
