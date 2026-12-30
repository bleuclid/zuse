//! Recompute router comparisons from their recorded CSV samples. Relative
//! arguments resolve in the experiment directory, as in its reproduction guide.
use super::*;
#[path = "base64/report.rs"]
mod base64;
#[path = "literals/direct.rs"]
mod direct;
#[path = "globs/report.rs"]
mod globs;
#[path = "jpeg/report.rs"]
mod jpeg;
#[path = "literals/report.rs"]
mod literals;
#[path = "lz4/report.rs"]
mod lz4;
#[path = "maps/report.rs"]
mod maps;
#[path = "matched-controls/report.rs"]
mod matched;
#[path = "multi/analyze.rs"]
mod multi;
#[path = "numbers/report.rs"]
mod numbers;
#[path = "pages/report.rs"]
mod pages;
#[path = "readers/report.rs"]
mod readers;
#[path = "search/analyze.rs"]
mod search;
#[path = "utf8/report.rs"]
mod utf8;
#[path = "valid/report.rs"]
mod valid;
#[path = "zstd/report.rs"]
mod zstd;

pub fn run(name: &str) -> Result<()> {
    let args: Vec<String> = std::env::args().skip(3).collect();
    let task: fn(&[String]) -> Result<()> = match name {
        "base64" => base64::run,
        "globs" => globs::run,
        "jpeg" => jpeg::run,
        "literals" => literals::run,
        "direct" => direct::run,
        "lz4" => lz4::run,
        "maps" => maps::run,
        "matched-controls" => matched::run,
        "multi" => multi::run,
        "numbers" => numbers::run,
        "pages" => pages::run,
        "readers" => readers::run,
        "search" => search::run,
        "utf8" => utf8::run,
        "valid" => valid::run,
        "zstd" => zstd::run,
        _ => return Err(format!("unknown router report {name}").into()),
    };
    let dir = if name == "direct" { "literals" } else { name };
    std::env::set_current_dir(Path::new("docs/samples/router").join(dir))?;
    task(&args)
}
fn read(input: impl std::io::Read) -> Result<Vec<Row>> {
    Ok(csv::Reader::from_reader(input)
        .deserialize()
        .collect::<std::result::Result<_, _>>()?)
}
fn rows(path: impl AsRef<Path>) -> Result<Vec<Row>> {
    read(fs::File::open(path)?)
}
fn num(row: &Row, key: &str) -> u64 {
    row[key].parse().unwrap_or_else(|_| panic!("invalid {key}"))
}
fn ratio(row: &Row, a: &str, b: &str) -> f64 {
    num(row, a) as f64 / num(row, b) as f64
}
fn stats(xs: impl Iterator<Item = f64>) -> (f64, usize) {
    let xs: Vec<_> = xs.collect();
    let wins = xs.iter().filter(|&&x| x > 1.).count();
    (median(xs), wins)
}
fn rounded(x: f64, precision: usize) -> String {
    let value = format!("{x:.precision$}");
    let s = value.trim_end_matches('0');
    if s.ends_with('.') {
        format!("{s}0")
    } else {
        s.into()
    }
}
fn summary(xs: impl Iterator<Item = f64>) -> String {
    let (speed, wins) = stats(xs);
    format!("{} {wins}", rounded(speed, 3))
}
fn same(a: &Row, b: &Row, keys: &[&str]) -> bool {
    keys.iter().all(|&k| a[k] == b[k])
}
