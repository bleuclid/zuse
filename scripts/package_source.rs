//! Retain the unpublished local dependencies and fixtures in the source archive.
use super::*;
use std::io::Write;

pub fn package() -> Result<()> {
    let archive = "target/package/zuse-source.tar.gz";
    fs::create_dir_all("target/package")?;
    let paths = output(Command::new("git").args(["ls-files", "-z"]))?;
    if paths.is_empty() {
        return Err("no tracked files to package".into());
    }
    let mut tar = Command::new("tar")
        .env("COPYFILE_DISABLE", "1")
        .args(["-czf", archive, "--null", "-T", "-"])
        .stdin(Stdio::piped())
        .spawn()?;
    let written = tar.stdin.take().unwrap().write_all(&paths);
    let status = tar.wait()?;
    written?;
    if !status.success() {
        return Err(format!("tar failed with {status}").into());
    }
    let work = temporary("bundle")?;
    println!("Checking {archive} in {}", work.display());
    run(Command::new("tar").args(["-xzf", archive, "-C"]).arg(&work))?;
    let cargo = || {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&work);
        cmd
    };
    let actual = output(cargo().args([
        "run",
        "--locked",
        "--quiet",
        "--release",
        "--manifest-path",
        "engine/Cargo.toml",
        "--",
        "router",
        "--catalog",
    ]))?;
    if actual != fs::read(work.join("engine/optimizations.json"))? {
        return Err("bundled router output differs from engine/optimizations.json".into());
    }
    run(cargo().args([
        "test",
        "--locked",
        "--release",
        "--manifest-path",
        "engine/Cargo.toml",
        "router::",
    ]))?;
    run(cargo().args(["test", "--release", "--locked", "--all-features"]))
}
