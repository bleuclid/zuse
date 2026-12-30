use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        for g in rows(file)?.chunk_by(|a, b| same(a, b, &["data", "case"])) {
            assert_eq!(g.len(), 20);
            println!(
                "{file} ('{}', '{}') {}",
                g[0]["data"],
                g[0]["case"],
                summary(g.iter().map(|r| ratio(r, "zglob_ns", "direct_ns")))
            );
        }
    }
    Ok(())
}
