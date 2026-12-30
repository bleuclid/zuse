use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        let data = rows(file)?;
        assert_eq!(data.len(), 200);
        println!("{file}");
        for g in data.chunk_by(|a, b| same(a, b, &["dataset", "case"])) {
            assert_eq!(g.len(), 20);
            assert_eq!(g.iter().filter(|r| r["first"] == "glob").count(), 10);
            let (speed, wins) = stats(g.iter().map(|r| ratio(r, "glob_ns", "globset_ns")));
            let first = &g[0];
            println!(
                "{} {} {} {speed:.3}x {wins} /20",
                first["dataset"], first["case"], first["matched_paths"]
            );
        }
    }
    Ok(())
}
