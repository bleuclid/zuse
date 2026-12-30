//! Include fallback costs when measuring a routing decision on held-out data.
use super::*;

pub(super) fn run(paths: &[PathBuf]) -> Result<()> {
    let mut cases = BTreeMap::<String, Vec<(bool, f64, usize)>>::new();
    for path in paths {
        let mut expected = BTreeSet::from([
            "ascii", "unicode", "tiny", "runs", "small", "full", "search",
        ]);
        let mut data = csv::Reader::from_path(path)?;
        let key = |row: &Row| Ok((row["case"].clone(), row["candidate"].parse::<bool>()?));
        for ((name, selected), rows) in groups(&mut data, key, 7)? {
            if !expected.remove(name.as_str())
                || (selected && matches!(name.as_str(), "unicode" | "tiny" | "full"))
            {
                return Err(format!("unexpected route for {name}").into());
            }
            rounds(&rows, 0, 24)?;
            let (ratio, wins) = paired(&rows, "base_ns", "routed_ns")?;
            cases.entry(name).or_default().push((selected, ratio, wins));
        }
    }
    for (name, data) in cases {
        let used = data.iter().filter(|d| d.0).count();
        let wins: usize = data.iter().map(|d| d.2).sum();
        let ratios = data.iter().map(|d| d.1);
        let low = ratios.clone().fold(f64::INFINITY, f64::min);
        let high = ratios.fold(0., f64::max);
        println!(
            "{name:10} candidate {used}/{}  {low:.3}–{high:.3}x  wins {wins}/{}",
            data.len(),
            24 * data.len()
        );
    }
    Ok(())
}
