use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        let data = rows(file)?;
        println!("{file}");
        for g in data.chunk_by(|a, b| same(a, b, &["data", "case", "mode"])) {
            assert_eq!(g.len(), 20);
            let pairs = g.iter().map(|r| {
                ratio(
                    r,
                    "globset_ns",
                    if r["fast_ns"].is_empty() {
                        "direct_ns"
                    } else {
                        "fast_ns"
                    },
                )
            });
            println!(
                "{} {} {} {}",
                g[0]["data"],
                g[0]["case"],
                g[0]["mode"],
                summary(pairs)
            );
        }
    }
    Ok(())
}
