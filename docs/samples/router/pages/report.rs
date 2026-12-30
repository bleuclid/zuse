use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        let data = rows(file)?;
        assert_eq!(data.len(), 144);
        println!(
            "{file} median us zsort/itertools/prefix/window | paired speedup vs zsort and wins"
        );
        for kind in ["wide", "ties"] {
            for off in [0, 500, 45000] {
                let g: Vec<_> = data
                    .iter()
                    .filter(|r| r["keys"] == kind && num(r, "offset") == off)
                    .collect();
                assert_eq!(g.len(), 24);
                print!("{kind} {off}");
                let fields = ["zsort_ns", "itertools_ns", "prefix_ns", "window_ns"];
                for k in fields {
                    let us = median(g.iter().map(|r| num(r, k) as f64).collect()) / 1000.;
                    print!(" {}", rounded(us, 1));
                }
                print!(" | ");
                for k in &fields[1..] {
                    print!("{}  ", summary(g.iter().map(|r| ratio(r, "zsort_ns", k))));
                }
                println!();
            }
        }
    }
    Ok(())
}
