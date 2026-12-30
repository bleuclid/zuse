//! Repository maintenance tools. Keep these dependencies out of the toolkit.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Row = BTreeMap<String, String>;
mod allocators;
mod art;
#[path = "combined.rs"]
mod combined_check;
mod depth;
mod huffman;
mod pointers;
mod profiles;
mod programs;
#[path = "../docs/samples/refresh-initial/report.rs"]
mod refresh;
#[path = "../docs/samples/refresh-initial/analyze_suite.rs"]
mod refresh_suite;
mod retest;
#[path = "../docs/samples/selected-six-final/report.rs"]
mod six;
mod slots;
#[path = "../docs/samples/combined/reports.rs"]
mod suite;
mod typed_json;
mod verify_release;
fn decimal(value: f64, precision: usize) -> String {
    format!(
        "{:?}",
        format!("{value:.precision$}").parse::<f64>().unwrap()
    )
}
#[path = "../docs/samples/record-reuse/alloc/report.rs"]
mod alloc;
mod audit;
mod bert_ids;
mod bert_languages;
mod coverage;
mod inventory;
mod preview;
mod public_baselines;
#[path = "../docs/samples/router/reports.rs"]
mod reports;
#[path = "../docs/samples/zuse-engine/rounds.rs"]
mod rounds;
#[path = "../docs/samples/selected-six-final/systems.rs"]
mod systems;
#[path = "../docs/samples/zuse-engine/verify.rs"]
mod verify;
fn load(name: &str) -> Result<Vec<Row>> {
    Ok(
        csv::Reader::from_path(format!("docs/samples/zuse-engine/{name}.csv"))?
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
        Some("--help") | None => println!("zuse-maintain COMMAND\n  check | check-typed-json [ARCHIVE] | package-source | verify-release | verify-tuner\n  audit | verify | features | inventory [--write or --json]\n  preview | art | rounds | baselines | coverage\n  profiles [--check] | programs | retest CASE:PROFILE ...\n  router NAME [FILES...] | suite NAME [FILES...] | six STUDY\n  refresh | refresh-suite | combined-check | alloc | systems\n  allocators | depth | slots | huffman | pointers | typed-json\n  bert-ids | bert-languages [--check]"),
        Some("check") => verify_release::check::run_checks()?,
        Some("check-typed-json") => verify_release::typed::verify(args.next().map(|p| cwd.join(p)))?,
        Some("package-source") => verify_release::bundle::package()?,
        Some("verify-release") => verify_release::verify()?,
        Some("verify-tuner") => verify_release::tuner::verify()?,
        Some("inventory") => inventory::run(&args.next().unwrap_or_default())?,
        Some("rounds") => println!("{}", serde_json::to_string(&rounds::curves()?)?),
        Some("suite") => suite::run(&args.next().ok_or("missing suite name")?,args.map(|p|cwd.join(p).to_string_lossy().into_owned()).collect())?,
        Some("art") => art::run()?,
        Some("refresh-suite")=>refresh_suite::run()?,
        Some("combined-check")=>combined_check::run()?,
        Some("typed-json")=>typed_json::run()?,
        Some("refresh")=>refresh::run()?,
        Some("features")=>println!("{}",audit::features()?.join(" ")),
        Some("retest")=>retest::run(&cwd,args.collect())?,
        Some("six")=>print!("{}",six::run(&args.next().ok_or("expected study name")?)?),
        Some("allocators")=>allocators::run()?,Some("depth")=>depth::run()?,Some("slots")=>slots::run()?,Some("pointers")=>pointers::run()?,
        Some("profiles") => profiles::run(match args.next().as_deref(){Some("--check")=>true,None=>false,_=>return Err("expected --check".into())})?,
        Some("programs") => programs::run()?,
        Some("huffman") => huffman::run()?,
        Some("router") => reports::run(&args.next().ok_or("missing router report")?)?,
        Some("preview") => print!("{}",preview::html()?),
        Some("audit") => audit::run()?,
        Some("alloc") => alloc::run()?,
        Some("systems") => systems::run()?,
        Some("bert-ids") => bert_ids::run()?,
        Some("bert-languages") => bert_languages::run(match args.next().as_deref(){Some("--check")=>true,None=>false,_=>return Err("expected --check".into())})?,
        Some("coverage") => coverage::run()?,
        Some("baselines") => public_baselines::run()?,
        Some("verify") => verify::run()?,
        _ => return Err("use --help for maintenance commands".into()),
    }
    Ok(())
}
