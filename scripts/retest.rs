//! Re-time frozen release binaries on a dedicated Linux benchmark CPU.
use super::*;
use serde_json::{json, Value};
use std::{process::Command, time::Instant};
fn spec(s: &str) -> Result<(&str, &str)> {
    let (name, profile) = s.split_once(':').ok_or("expected case:profile")?;
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        || !profiles::MODES.contains(&profile)
    {
        return Err("expected a benchmark ID and single, thin or fat".into());
    }
    Ok((name, profile))
}
fn measure(dir: &Path, name: &str, profile: &str, checksum: &str) -> Result<Value> {
    let mut ns = profiles::Times::new();
    for i in 0..12 {
        let mut order = ["base", profile];
        if i % 2 == 1 {
            order.reverse()
        }
        for mode in order {
            let mut cmd = Command::new(dir.join(format!("{mode}/release/zb_{name}")));
            cmd.current_dir(dir);
            let start = Instant::now();
            let output = cmd.output()?;
            let elapsed = start.elapsed().as_nanos().try_into()?;
            if !output.status.success()
                || std::str::from_utf8(&output.stdout)?
                    .split_whitespace()
                    .next_back()
                    != Some(checksum)
            {
                return Err(format!("invalid output for {name} {mode}").into());
            }
            ns.entry(mode.into()).or_default().push(elapsed);
        }
    }
    Ok(json!({"case":name,"ns":ns,"checksum":checksum}))
}
pub fn run(dir: &Path, args: Vec<String>) -> Result<()> {
    if !cfg!(target_os = "linux") {
        return Err("retest requires Linux and taskset".into());
    }
    let checks: Value =
        serde_json::from_slice(&fs::read(dir.join("../../zbench/checksums/main.json"))?)?;
    let cpu = std::env::var("ZQ_CPUS")?
        .split(',')
        .next()
        .unwrap()
        .parse::<usize>()?;
    if !Command::new("taskset")
        .args(["-pc", &cpu.to_string(), &std::process::id().to_string()])
        .output()?
        .status
        .success()
    {
        return Err("CPU affinity failed".into());
    }
    for arg in &args {
        let (name, profile) = spec(arg)?;
        println!(
            "{}",
            measure(
                dir,
                name,
                profile,
                checks[name].as_str().ok_or("missing checksum")?
            )?
        );
    }
    Ok(())
}
#[test]
fn validate_cases() {
    assert!(spec("iter_numeric:thin").is_ok());
    for invalid in ["../foo:thin", "x:../../bin", "foo:base", "foo"] {
        assert!(spec(invalid).is_err())
    }
}
