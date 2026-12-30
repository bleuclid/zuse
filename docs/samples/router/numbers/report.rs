use super::*;
pub(super) fn run(_: &[String]) -> Result<()> {
    for file in ["forward.csv", "reverse.csv"] {
        let data = rows(file)?;
        for col in ["round", "time"] {
            for width in ["u32", "u64"] {
                let g: Vec<_> = data
                    .iter()
                    .filter(|r| r["column"] == col && r["width"] == width)
                    .collect();
                assert_eq!(g.len(), 24);
                let us = median(g.iter().map(|r| num(r, "itoa_ns") as f64).collect()) / 1000.;
                print!("{file} {col} {width} {} itoa us {us:?} ", g[0]["values"]);
                for k in ["write_ns", "to_string_ns", "lexical_ns"] {
                    print!("{k} {} ", summary(g.iter().map(|r| ratio(r, k, "itoa_ns"))));
                }
                println!();
            }
        }
    }
    Ok(())
}
