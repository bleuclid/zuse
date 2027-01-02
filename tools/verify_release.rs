//! Release workflow. Keep each verification stage independently runnable.
use crate::Result;
use std::{
    env, fs,
    path::PathBuf,
    process::{Command, Stdio},
};

#[path = "package_source.rs"]
pub mod bundle;
#[path = "check.rs"]
pub mod check;
#[path = "../zuse-research/zbuild/verify_tuner.rs"]
pub mod tuner;
#[path = "check_typed_json.rs"]
pub mod typed;

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!(
            "{} failed with {status}",
            cmd.get_program().to_string_lossy()
        )
        .into());
    }
    Ok(())
}

fn output(cmd: &mut Command) -> Result<Vec<u8>> {
    let out = cmd.stderr(Stdio::inherit()).output()?;
    if !out.status.success() {
        return Err(format!(
            "{} failed with {}",
            cmd.get_program().to_string_lossy(),
            out.status
        )
        .into());
    }
    Ok(out.stdout)
}

fn temporary(prefix: &str) -> Result<PathBuf> {
    let root = env::temp_dir().canonicalize()?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    for n in 0..1024 {
        let work = root.join(format!("zuse-{prefix}-{}-{n}", std::process::id()));
        match builder.create(&work) {
            Ok(()) => return Ok(work),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err("cannot reserve temporary work directory".into())
}

pub fn verify() -> Result<()> {
    crate::audit::run()?;
    check::run_checks()?;
    typed::verify(None)?;
    run(Command::new("cargo").args(["build", "--release", "--locked", "--features", "tuner"]))?;
    // Cargo normalizes path dependencies in .crate archives. Supply the
    // unpublished backends only for this check and ship the full bundle.
    run(Command::new("cargo").args([
        "package",
        "--locked",
        "--all-features",
        "--config",
        r#"patch.crates-io.zuse-byte-lines.path="zuse-research/zio""#,
        "--config",
        r#"patch.crates-io.str-aggregate.path="zuse-research/zmap""#,
        "--config",
        r#"patch.crates-io.zuse-json-parser.path="zuse-research/zjson/parser""#,
    ]))?;
    bundle::package()
}
