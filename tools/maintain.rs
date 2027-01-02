//! Repository maintenance tools. Keep these dependencies out of the library.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Row = BTreeMap<String, String>;
mod art;
mod verify_release;
mod suite;
mod audit;
mod inventory;
mod preview;
#[path = "../docs/benchmarks/zuse-engine/rounds.rs"]
mod rounds;
#[path = "../docs/benchmarks/zuse-engine/verify.rs"]
mod verify;
fn load(name: &str) -> Result<Vec<Row>> {
    Ok(
        csv::Reader::from_path(format!("docs/benchmarks/zuse-engine/{name}.csv"))?
            .deserialize()
            .collect::<std::result::Result<_, _>>()?,
    )
}
fn median(mut xs: Vec<f64>) -> f64 {
    assert!(!xs.is_empty() && xs.iter().all(|v| v.is_finite()));
    xs.sort_by(f64::total_cmp);
    (xs[(xs.len() - 1) / 2] + xs[xs.len() / 2]) / 2.
}
fn geomean(xs: &[f64]) -> f64 {
    assert!(xs.iter().all(|&v| v > 0. && v.is_finite()));
    (xs.iter().map(|x| x.ln()).sum::<f64>() / xs.len() as f64).exp()
}
fn main() -> Result<()> {
    let cwd = std::env::current_dir()?;
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())?;
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--help") | None => println!("zuse-maintain COMMAND\n  check | check-typed-json [ARCHIVE] | package-source | verify-release | verify-tuner\n  audit | verify | features | inventory [--write or --json]\n  preview | art | rounds | suite NAME [FILES...]"),
        Some("check") => verify_release::check::run_checks()?,
        Some("check-typed-json") => verify_release::typed::verify(args.next().map(|p| cwd.join(p)))?,
        Some("package-source") => verify_release::bundle::package()?,
        Some("verify-release") => verify_release::verify()?,
        Some("verify-tuner") => verify_release::tuner::verify()?,
        Some("inventory") => inventory::run(&args.next().unwrap_or_default())?,
        Some("rounds") => println!("{}", serde_json::to_string(&rounds::curves()?)?),
        Some("suite") => suite::run(&args.next().ok_or("missing suite name")?,args.map(|p|cwd.join(p).to_string_lossy().into_owned()).collect())?,
        Some("art") => art::run()?,
        Some("features")=>println!("{}",audit::features()?.join(" ")),
        Some("preview") => print!("{}",preview::html()?),
        Some("audit") => audit::run()?,
        Some("verify") => verify::run()?,
        _ => return Err("use --help for maintenance commands".into()),
    }
    Ok(())
}
