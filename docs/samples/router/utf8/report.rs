use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        let data = rows(file)?;
        let mut seen = BTreeSet::new();
        for key in &data {
            if !seen.insert((&key["case"], &key["bytes"])) {
                continue;
            }
            let g: Vec<_> = data
                .iter()
                .filter(|r| same(r, key, &["case", "bytes"]))
                .collect();
            assert_eq!(g.len(), 18);
            print!("{file} {} {} ", key["case"], key["bytes"]);
            for k in ["compat_ns", "basic_ns"] {
                print!("{k} {} ", summary(g.iter().map(|r| ratio(r, "std_ns", k))));
            }
            println!();
        }
        assert_eq!(seen.len(), 14);
    }
    Ok(())
}
