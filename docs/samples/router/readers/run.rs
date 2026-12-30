// Compile and run from docs/samples/router/readers. Only CSV goes to stdout.
#[path = "../../run_support.rs"]
mod support;

use std::{env, io, process::Command};
use support::run;

fn main() -> io::Result<()> {
    run(Command::new("cargo").args([
        "build",
        "--release",
        "--locked",
        "-j1",
        "--target-dir",
        "target",
    ]))?;
    let binary = env::current_dir()?.join("target/release/router-readers");
    run(Command::new(binary).current_dir("../../../..").args([
        "docs/samples/coverage/api/text8-forward.csv",
        "README.md",
        "docs/samples/pointers/plan-forward.txt",
        "zuse-toolkit/zio/src/lib.rs",
        "docs/samples/coverage/api/io8-forward.csv",
    ]))
}
