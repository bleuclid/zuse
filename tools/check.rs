//! Run isolated feature checks in addition to the all-features build.
use super::*;
pub fn run_checks() -> Result<()> {
    run(Command::new("cargo").args([
        "test",
        "--locked",
        "--release",
        "--manifest-path",
        "engine/Cargo.toml",
    ]))?;
    run(Command::new("cargo").args(["test", "--locked", "--manifest-path", "tools/Cargo.toml"]))?;
    crate::verify::run()?;
    crate::suite::run("routing", vec![])?;
    for dir in [
        "docs/benchmarks/phase-three",
        "docs/benchmarks/phase-three/repeat",
    ] {
        let actual = output(Command::new(env::current_exe()?).args(["suite", "phase-three", dir]))?;
        if actual != fs::read(format!("{dir}/results.csv"))? {
            return Err(format!("phase-three results differ in {dir}").into());
        }
    }
    for feature in crate::audit::features()? {
        run(Command::new("cargo").args([
            "check",
            "--locked",
            "--all-targets",
            "--no-default-features",
            "--features",
            &feature,
        ]))?;
    }
    for args in [
        &["--no-default-features"][..],
        &["--features", "zjson"],
        &["--features", "zjson-parse"],
        &["--features", "zjson-parse,zjson", "--test", "typed_json"],
        &[
            "--features",
            "zjson,serde_json/preserve_order",
            "--test",
            "check_pointer",
        ],
        &["--features", "phase3", "--test", "routing"],
        &["--all-features"],
        &["--manifest-path", "zuse-research/zmap/Cargo.toml"],
        &["--manifest-path", "zuse-research/zio/Cargo.toml"],
    ] {
        run(Command::new("cargo")
            .args(["test", "--locked", "--release"])
            .args(args))?;
    }
    Ok(())
}
