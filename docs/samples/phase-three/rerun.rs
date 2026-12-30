// Compile and run from docs/samples/phase-three.
#[path = "../run_support.rs"]
mod support;

use std::{
    env,
    fs::{self, File},
    io,
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};
use support::run;

const TRIALS: [(&str, &str); 4] = [
    ("decimal", "zuse-lines-controls"),
    ("search", "phase3-search"),
    ("sort", "phase-three-sort"),
    ("utf8", "zuse-utf8-controls"),
];

fn main() -> io::Result<()> {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let output = env::temp_dir().join(format!("zuse-phase3-{}-{id}", process::id()));
    fs::create_dir(&output)?;
    println!("Results in {}", output.display());
    for (topic, _) in TRIALS {
        fs::create_dir(output.join(topic))?;
        for action in ["test", "build"] {
            run(Command::new("cargo").current_dir(topic).args([
                action,
                "--locked",
                "--release",
                "--target-dir",
                "target",
            ]))?;
        }
    }
    for (topic, binary) in TRIALS {
        let mut seeds = Vec::new();
        for file in fs::read_dir(topic)? {
            let name = file?.file_name();
            if let Some(seed) = name
                .to_str()
                .and_then(|s| s.strip_suffix(".csv"))
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            {
                seeds.push(seed.to_owned());
            }
        }
        if seeds.is_empty() {
            return Err(io::Error::other(format!("no trial seeds in {topic}")));
        }
        seeds.sort();
        for seed in seeds {
            let mut trial = Command::new(
                env::current_dir()?
                    .join(topic)
                    .join("target/release")
                    .join(binary),
            );
            trial.current_dir(topic).arg(&seed);
            if topic == "search" {
                trial.arg("../../coverage/api");
            }
            let csv = File::create_new(output.join(topic).join(format!("{seed}.csv")))?;
            run(trial.stdout(csv))?;
        }
    }
    run(Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--locked",
            "--manifest-path",
            "../../../scripts/Cargo.toml",
            "--",
            "suite",
            "phase-three",
        ])
        .arg(&output)
        .stdout(File::create_new(output.join("results.csv"))?))
}
