// Compile and run from docs/samples/router/literals.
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
    let prefix = env::args().nth(1).unwrap_or_else(|| "fresh-control".into());
    let root = patched_glob::root();
    let tmp = patched_glob::prepare(&root)?;
    let manifest = tmp.join("Cargo.toml");
    fs::write(
        &manifest,
        format!(
            r#"[package]
name="control"
version="0.1.0"
edition="2024"
publish=false
[[bin]]
name="control"
path={:?}
[dependencies]
glob={{path="glob-0.3.4"}}
"#,
            env::current_dir()?.join("control.rs")
        ),
    )?;
    run(Command::new("cargo")
        .args(["build", "--offline", "--release", "-j1", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(tmp.join("target")))?;
    for i in 1..=2 {
        run(Command::new(tmp.join("target/release/control"))
            .arg(root.join("docs/samples/router/globs"))
            .stdout(File::create_new(format!("{prefix}{i}.csv"))?))?;
    }
    Ok(())
}
