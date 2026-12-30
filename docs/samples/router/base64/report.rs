use super::*;
pub(super) fn run(_: &[String]) -> Result<()> {
    for seed in [4138, 90371] {
        let data = rows(format!("{seed}.csv"))?;
        assert_eq!(data.len(), 432);
        println!("seed {seed} operation, bytes, simd-vs-023 median and wins, simd-vs-022 median and wins");
        let sizes: BTreeSet<_> = data.iter().map(|r| num(r, "bytes")).collect();
        for mode in ["encode", "decode"] {
            for n in &sizes {
                let cases: Vec<_> = data
                    .iter()
                    .filter(|r| num(r, "bytes") == *n && r["mode"] == mode)
                    .collect();
                assert_eq!(cases.len(), 24);
                print!("{mode} {n} ");
                for k in ["base64_023_ns", "base64_022_ns"] {
                    print!("{} ", summary(cases.iter().map(|r| ratio(r, k, "simd_ns"))));
                }
                println!();
            }
        }
    }
    Ok(())
}
