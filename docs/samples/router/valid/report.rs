use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    for file in args {
        println!("{file} smooth relative to std compat basic ascii-shortcut");
        for g in rows(file)?.chunk_by(|a, b| a["name"] == b["name"]) {
            assert_eq!(g.len(), 20);
            print!("{}", g[0]["name"]);
            let keys = ["std_ns", "compat_ns", "basic_ns", "ascii_ns"];
            for k in keys {
                let (speed, _) = stats(g.iter().map(|r| ratio(r, k, "smooth_ns")));
                print!(" {}", rounded(speed, 3));
            }
            let wins = g
                .iter()
                .filter(|r| keys.iter().all(|k| num(r, k) > num(r, "smooth_ns")))
                .count();
            println!(" {wins}");
        }
    }
    Ok(())
}
