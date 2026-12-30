// Shared by the standalone benchmark runners compiled with rustc.
use std::{io, process::Command};

pub fn run(cmd: &mut Command) -> io::Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(io::Error::other(format!("{cmd:?} exited with {status}")));
    }
    Ok(())
}
