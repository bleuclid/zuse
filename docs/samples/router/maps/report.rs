use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        let data = rows(file)?;
        assert!(data
            .iter()
            .all(|r| r.values().all(|v| v.parse::<u64>().is_ok())));
        println!("{file}");
        for n in data
            .iter()
            .map(|r| num(r, "distinct"))
            .collect::<BTreeSet<_>>()
        {
            let g: Vec<_> = data.iter().filter(|r| num(r, "distinct") == n).collect();
            assert_eq!(g.len(), 24);
            print!("{n} ");
            for (a, b) in [("zmap", "hashbrown"), ("std", "zmap"), ("std", "hashbrown")] {
                let ka = format!("{a}_ns");
                let kb = format!("{b}_ns");
                print!(
                    "{b}-vs-{a} {} ",
                    summary(g.iter().map(|r| ratio(r, &ka, &kb)))
                );
            }
            println!();
        }
    }
    Ok(())
}
