use super::*;
pub(super) fn run(_: &[String]) -> Result<()> {
    for g in read(std::io::stdin().lock())?.chunk_by(|a, b| a["input"] == b["input"]) {
        println!("{} {} {}", g[0]["input"], g.len(), g[0]["lines"]);
        for k in ["bstr_ns", "linereader_ns", "std_ns"] {
            let (speed, wins) = stats(g.iter().map(|r| ratio(r, k, "zio_ns")));
            println!("{k} zio median {speed:.4}x wins {wins}");
        }
    }
    Ok(())
}
