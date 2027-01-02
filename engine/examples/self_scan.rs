//! Replay the scanner optimization through the serial supervisor on a private
//! snapshot. The edit is fixed ahead of time and never sees the held-out input.
use serde_json::json;
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn git(app: &Path, args: &[&str]) -> Result<()> {
    if !Command::new("git")
        .args([
            "-c",
            "user.name=Zuse",
            "-c",
            "user.email=local@zuse.invalid",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .current_dir(app)
        .status()?
        .success()
    {
        return Err("git failed".into());
    }
    Ok(())
}

fn reference(src: &str) -> Result<String> {
    let (prefix, tail) = src
        .split_once("    let matcher = aho_corasick")
        .ok_or("matcher moved")?;
    let (_, suffix) = tail.split_once("    let mut hits").ok_or("hits moved")?;
    let result = format!("{prefix}    let mut hits{suffix}")
        .replace("signals(&matcher, &keys, line)", "find(&keys, line)")
        .replace("#[cfg(test)]\n// Earliest", "// Earliest")
        .replace("fn signals<'a>(", "#[cfg(test)]\nfn signals<'a>(");
    if !result.contains("for signal in find(&keys, line)") {
        return Err("missing reference search".into());
    }
    Ok(result)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let scanner = include_str!("../src/scan.rs");
    if args.len() == 1 && args[0] == "--worker" {
        let job: serde_json::Value = serde_json::from_reader(std::io::stdin())?;
        let file = Path::new("engine/src/scan.rs");
        if job["target"] != "scan"
            || job["research"]["operation"] != "multi-pattern-search"
            || fs::read_to_string(file)? != reference(scanner)?
        {
            return Err("unexpected worker context".into());
        }
        fs::write(file, scanner)?;
        println!("Use a leftmost-longest multi-pattern automaton once per project.");
        return Ok(());
    }
    let [dest, holdout] = args.as_slice() else {
        return Err("expected NEW_DIRECTORY HELD_OUT_RUST_PROJECT".into());
    };
    let holdout = fs::canonicalize(holdout)?;
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = engine.parent().unwrap();
    if holdout.starts_with(root)
        || engine.starts_with(&holdout)
        || !holdout.join("Cargo.toml").is_file()
    {
        return Err("use an independent Cargo project outside Zuse".into());
    }
    fs::create_dir(dest)?;
    let dest = fs::canonicalize(dest)?;
    if dest.starts_with(root) || dest.starts_with(&holdout) {
        return Err("keep run outside inputs".into());
    }
    let app = dest.join("app");
    fs::create_dir_all(app.join("engine/src"))?;
    fs::create_dir(app.join("mcp"))?;
    for name in [
        "engine/optimizations.json",
        "mcp/catalog.json",
        ".gitignore",
        "engine/Cargo.toml",
    ] {
        fs::copy(root.join(name), app.join(name))?;
    }
    // Include tracked catalog links and all sources used by integrity tests.
    let files = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()?;
    if !files.status.success() {
        return Err("cannot list verification inputs".into());
    }
    for f in std::str::from_utf8(&files.stdout)?.split_terminator('\0') {
        if (f.starts_with("engine/") && !f.starts_with("engine/src/")) || app.join(f).exists() {
            continue;
        }
        let dest = app.join(f);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(root.join(f), dest)?;
    }
    fs::copy(engine.join("Cargo.lock"), app.join("engine/Cargo.lock"))?;
    fs::write(
        app.join("engine/Cargo.toml"),
        format!(
            "{}\n[workspace]\n",
            fs::read_to_string(engine.join("Cargo.toml"))?
        ),
    )?;
    fs::write(app.join("engine/src/scan.rs"), reference(scanner)?)?;
    git(&app, &["init", "-q"])?;
    git(&app, &["add", "."])?;
    git(&app, &["commit", "-qm", "Reference source matcher"])?;
    let exe = env::current_exe()?;
    let bin = "./target/release/zuse-engine";
    let cfg = json!({"worker":[exe,"--worker"],"cycles":1,"pairs":10,
 "build":["cargo","build","--manifest-path","engine/Cargo.toml","--release","--offline","--locked"],
 "test":["cargo","test","--manifest-path","engine/Cargo.toml","--release","--offline","--locked"],
 "profile":[bin,"profile-scan",engine],"train":[bin,"scan",engine],
 "validation":[bin,"scan",root.join("zuse-research/zjson/parser")],"final":[bin,"scan",holdout],
 "frozen":["Cargo.toml","engine/Cargo.lock","engine/Cargo.toml","mcp/catalog.json","engine/optimizations.json"]});
    let file = dest.join("config.json");
    fs::write(&file, serde_json::to_vec_pretty(&cfg)?)?;
    let supervisor = exe
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("zuse-engine{}", env::consts::EXE_SUFFIX));
    if !Command::new(supervisor)
        .arg("run")
        .arg(file)
        .arg(app)
        .arg(dest.join("run"))
        .status()?
        .success()
    {
        return Err("trial failed, inspect state.json".into());
    }
    Ok(())
}
