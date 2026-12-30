//! Test the installed cargo-zuse using a disposable, dependency-free project.
use super::*;
pub fn verify() -> Result<()> {
    let demo = temporary("tuner")?;
    fs::create_dir(demo.join("src"))?;
    fs::write(
        demo.join("Cargo.toml"),
        r#"[package]
name = "zuse-fixture"
edition = "2021"
version = "0.0.0"
[features]
workload = []
[[bin]]
name = "summary"
path = "src/main.rs"
required-features = ["workload"]
"#,
    )?;
    fs::write(
        demo.join("src/main.rs"),
        r#"fn main() {
    let mut a: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    for i in 0..10_000_000 { a = a.rotate_left(7).wrapping_add(i); }
    println!("{a}");
}
"#,
    )?;
    for args in [
        &["generate-lockfile", "--offline"][..],
        &["zuse", "inspect", "--offline"],
        &[
            "zuse",
            "tune",
            "--offline",
            "--bin",
            "summary",
            "--features",
            "workload",
            "--out",
            "run",
            "--confirm-arg",
            "17",
            "--",
            "5",
        ],
    ] {
        run(Command::new("cargo").args(args).current_dir(&demo))?;
    }
    let results = demo.join("run/results.json");
    if fs::metadata(&results)?.len() == 0 {
        return Err("empty tuner results".into());
    }
    println!("Measurements in {}", results.display());
    Ok(())
}
