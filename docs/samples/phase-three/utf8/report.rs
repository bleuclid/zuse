//! Compare against the fastest UTF-8 control and against the matching guarded path.
use super::*;

const CONTROLS: [&str; 9] = [
    "std_ns",
    "guard_ns",
    "simd_basic_ns",
    "simd_compat_ns",
    "smooth_ns",
    "ps_basic_ns",
    "ps_compat_ns",
    "tpt_ns",
    "guarded_ns",
];

fn labels() -> BTreeSet<String> {
    let mut cases: BTreeSet<_> = [
        "paths",
        "names",
        "warm_file",
        "invalid_start",
        "invalid_center",
        "invalid_end",
        "variable_ascii",
        "variable_languages",
        "variable_blend",
        "variable_boundaries",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for kind in ["ascii", "unicode", "blend"] {
        for n in [7, 8, 15, 16, 17, 24, 31, 32, 48, 64, 128, 4096] {
            cases.insert(format!("{kind}{n}"));
        }
    }
    cases
}

pub(super) fn run(paths: &[PathBuf]) -> Result<()> {
    println!("seed case fastest_control speedup wins_of_20 vs_guarded");
    for path in paths {
        let mut data = csv::Reader::from_path(path)?;
        if data
            .headers()?
            .iter()
            .filter(|k| k.ends_with("_ns"))
            .ne(CONTROLS.into_iter().chain(["zuse_ns"]))
        {
            return Err("incomplete control set".into());
        }
        let mut expected = labels();
        let mut file_seed = None;
        let key = |r: &Row| Ok((r["seed"].clone(), r["case"].clone()));
        for ((seed, label), rows) in groups(&mut data, key, expected.len())? {
            if !expected.remove(&label) || file_seed.get_or_insert_with(|| seed.clone()) != &seed {
                return Err("expected all UTF-8 cases for one seed per file".into());
            }
            rounds(&rows, 1, 20)?;
            for field in ["fields", "bytes", "valid", "loops"] {
                if rows.iter().any(|row| row[field] != rows[0][field]) {
                    return Err(format!("{label} changed {field} across rounds").into());
                }
            }
            let mut fastest = None;
            for method in CONTROLS {
                let ns = median(
                    rows.iter()
                        .map(|r| time(&r[method]))
                        .collect::<Result<_>>()?,
                );
                if fastest.is_none_or(|(_, best)| ns < best) {
                    fastest = Some((method, ns));
                }
            }
            let (method, _) = fastest.ok_or("missing control")?;
            let (ratio, wins) = paired(&rows, method, "zuse_ns")?;
            let (matched, _) = paired(&rows, "guarded_ns", "zuse_ns")?;
            println!(
                "{seed} {label} {} {ratio:.3} {wins} {matched:.3}",
                method.trim_end_matches("_ns")
            );
        }
    }
    Ok(())
}
