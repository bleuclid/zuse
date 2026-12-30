use super::*;
pub(super) fn run(_: &[String]) -> Result<()> {
    for (order, run) in ["forward", "reverse"].into_iter().enumerate() {
        let data = rows(format!("{run}.csv"))?;
        assert_eq!(data.len(), 120);
        let mut speeds = vec![];
        for case in ["lock", "rust", "csv", "jsonl", "svg"] {
            let g: Vec<_> = data.iter().filter(|r| r["case"] == case).collect();
            assert_eq!(g.len(), 24);
            for (i, r) in g.iter().enumerate() {
                assert_eq!(num(r, "round"), i as u64);
                assert_eq!(num(r, "first"), ((i % 2) ^ order) as u64);
            }
            let (speed, wins) = stats(g.iter().map(|r| ratio(r, "ruzstd_ns", "zstd_ns")));
            speeds.push(speed);
            println!("{run} {case} {speed:.4}x {wins} wins");
        }
        println!("{run} geometric mean {:.6}x", geomean(&speeds));
    }
    Ok(())
}
