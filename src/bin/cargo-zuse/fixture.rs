//! Standalone child process for the tuner's output and timeout tests.
#![forbid(unsafe_code)]
use std::{
    env,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

fn main() -> std::io::Result<()> {
    match env::args().nth(1).as_deref() {
        Some("stall") => thread::sleep(Duration::from_secs(5)),
        Some("close-stdout") => {
            // Replace this process so the pipe closes while the same PID stays alive.
            return Err(Command::new(env::current_exe()?)
                .arg("stall")
                .stdout(Stdio::null())
                .exec());
        }
        Some(text) => println!("{text}"),
        None => panic!("expected a fixture mode"),
    }
    Ok(())
}
