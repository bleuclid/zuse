//! Run Zuse Engine on a deterministic fixture. This worker only edits the demo.
#[path = "../../docs/benchmarks/cycles/demo.rs"]
mod demo;
use serde_json::{json, Value};
use std::{env, error::Error, fs, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn worker() -> Result<()> {
    let task: Value = serde_json::from_reader(std::io::stdin())?;
    let (old, new) = match task["target"].as_str() {
        Some("highest") => (
            "v.sort_unstable();\n    v[v.len() - 1]",
            "*v.iter().max().unwrap()",
        ),
        Some("middle") => (
            "v.sort_unstable();\n    v[v.len() / 2]",
            "*v.select_nth_unstable(v.len() / 2).1",
        ),
        _ => return Err("unexpected hotspot".into()),
    };
    let file = Path::new("src/stats.rs");
    let contents = fs::read_to_string(file)?;
    if contents.matches(old).count() != 1 {
        return Err("not the expected demo".into());
    }
    fs::write(file, contents.replace(old, new))?;
    println!("Tried {new}");
    Ok(())
}
fn main() -> Result<()> {
    let path = env::args_os().nth(1).ok_or("expected a new directory")?;
    if path == "--plan" {
        return demo::plan();
    }
    if path == "--worker" {
        return worker();
    }
    fs::create_dir(&path)?;
    let dest = fs::canonicalize(path)?;
    let app = dest.join("app");
    fs::create_dir_all(app.join("src"))?;
    fs::write(
        app.join("src/main.rs"),
        include_str!("../../docs/benchmarks/cycles/main.rs"),
    )?;
    fs::write(
        app.join("src/stats.rs"),
        include_str!("../../docs/benchmarks/cycles/stats.rs"),
    )?;
    fs::write(
        app.join("Cargo.toml"),
        "[package]\nname='stages'\nversion='0.1.0'\nedition='2021'\n",
    )?;
    fs::write(app.join(".gitignore"), "/target/\n")?;
    if !Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&app)
        .status()?
        .success()
    {
        return Err("lockfile".into());
    }
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &["commit", "-qm", "Baseline"],
    ] {
        if !Command::new("git")
            .current_dir(&app)
            .args([
                "-c",
                "user.name=Zuse",
                "-c",
                "user.email=demo@localhost",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .status()?
            .success()
        {
            return Err("fixture git setup".into());
        }
    }
    let exe = env::current_exe()?;
    let mut cfg = json!({"cycles":2,"pairs":10,"frozen":["src/main.rs","Cargo.toml","Cargo.lock"],"supervisor":[exe,"--plan"],"worker":[exe,"--worker"]});
    for key in ["build", "test"] {
        cfg[key] = json!(["cargo", key, "--offline", "--release", "--locked"])
    }
    for key in ["profile", "train", "validation", "final"] {
        cfg[key] = json!(["./target/release/stages", key])
    }
    let file = dest.join("config.json");
    fs::write(&file, serde_json::to_vec_pretty(&cfg)?)?;
    let bin = exe
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("zuse-engine{}", env::consts::EXE_SUFFIX));
    if !Command::new(bin)
        .arg("run")
        .arg(file)
        .arg(app)
        .arg(dest.join("run"))
        .status()?
        .success()
    {
        return Err("no verified result".into());
    }
    Ok(())
}
