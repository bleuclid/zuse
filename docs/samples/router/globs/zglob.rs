// Compile and run from docs/samples/router/globs.
#[path = "../patched_glob.rs"]
mod patched_glob;
#[path = "../../run_support.rs"]
mod support;
use std::{
    env,
    fs::{self, File},
    io,
    process::Command,
};
use support::run;

fn main() -> io::Result<()> {
    let prefix = env::args().nth(1).unwrap_or_else(|| "fresh-zglob".into());
    let tmp = patched_glob::prepare(&patched_glob::root())?;
    let here = env::current_dir()?;
    let manifest = tmp.join("Cargo.toml");
    fs::write(
        &manifest,
        format!(
            r#"[package]
name="router-zglobs"
edition="2024"
version="0.1.0"
publish=false
[[bin]]
name="router-zglobs"
path={:?}
[dependencies]
glob="=0.3.4"
globset="=0.4.22"
"#,
            here.join("src/main.rs")
        ),
    )?;
    let lock = fs::read_to_string("Cargo.lock")?
        .replace("name = \"router-globs\"", "name = \"router-zglobs\"");
    fs::write(tmp.join("Cargo.lock"), lock)?;
    run(Command::new("cargo")
        .args(["build", "--offline", "--release", "-j1", "--config"])
        .arg(format!(
            "patch.crates-io.glob.path={:?}",
            tmp.join("glob-0.3.4")
        ))
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--target-dir")
        .arg(here.join("target")))?;
    let mut report = Command::new("cargo");
    report.args([
        "run",
        "--quiet",
        "--locked",
        "--manifest-path",
        "../../../../scripts/Cargo.toml",
        "--",
        "router",
        "globs",
    ]);
    for i in 1..=2 {
        let csv = format!("{prefix}{i}.csv");
        run(Command::new("target/release/router-zglobs")
            .stdout(File::create_new(&csv)?)
            .stderr(File::create_new(format!("{prefix}{i}.log"))?))?;
        report.arg(csv);
    }
    run(&mut report)
}
