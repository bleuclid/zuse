//! Phase-two dashboard trials and isolated controls.
use super::*;

pub(super) fn run(paths: &[PathBuf]) -> Result<()> {
    println!("seed rows keys shape stock phase1 tuned wins_stock wins_phase1 wins_tuned");
    for path in paths {
        let name = seed(path)?;
        if !name.starts_with("control-") {
            dashboard(path, true)?;
            continue;
        }
        let mut data = csv::Reader::from_path(path)?;
        for (label, rows) in groups(&mut data, |row| Ok(row["case"].clone()), 20)? {
            rounds(&rows, 0, 24)?;
            let (ratio, wins) = paired(&rows, "control_ns", "zuse_ns")?;
            println!("{name} {label} {ratio:.3} {wins}");
        }
    }
    Ok(())
}
