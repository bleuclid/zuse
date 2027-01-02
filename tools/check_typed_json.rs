const MIRI: &str = r#"[package]
name = "scanner-miri"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
serde_json = { path = "../serde_json-1.0.157" }

[[bin]]
name = "scanner-miri"
path = "main.rs"
"#;
const STREAM: &str = r#"[package]
name = "typed-stream-parity"
edition = "2021"
version = "0.0.0"
publish = false

[dependencies]
stock = { package = "serde_json", version = "=1.0.157", features = ["raw_value"] }
patched = { package = "serde_json", path = "../serde_json-1.0.157", features = ["raw_value"] }
serde = { version = "1", features = ["derive"] }

[features]
extended = [
    "stock/preserve_order", "patched/preserve_order",
    "stock/arbitrary_precision", "patched/arbitrary_precision",
    "stock/float_roundtrip", "patched/float_roundtrip",
    "stock/unbounded_depth", "patched/unbounded_depth",
]

[[bin]]
name = "stream"
path = "stream.rs"
"#;

use super::*;
use std::{io::ErrorKind, path::Path};

fn cached_archive() -> Option<PathBuf> {
    let home = env::var_os("CARGO_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|s| PathBuf::from(s).join(".cargo")))?;
    let mut archives = fs::read_dir(home.join("registry/cache"))
        .ok()?
        .flatten()
        .map(|entry| entry.path().join("serde_json-1.0.157.crate"))
        .filter(|path| path.is_file())
        .collect::<Vec<_>>();
    archives.sort();
    archives.into_iter().next()
}

fn checksum(path: &Path, expected: &str) -> Result<()> {
    let hash = |cmd: &mut Command| cmd.stdin(fs::File::open(path)?).output();
    let out = match hash(&mut Command::new("sha256sum")) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            hash(Command::new("shasum").args(["-a", "256"]))?
        }
        result => result?,
    };
    if !out.status.success()
        || String::from_utf8(out.stdout)?.split_whitespace().next() != Some(expected)
    {
        return Err(format!("Unexpected SHA-256 for {}", path.display()).into());
    }
    Ok(())
}

// Compare names and file contents, including unexpected extra source files.
fn compare(left: &Path, right: &Path) -> Result<()> {
    if left.is_dir() && right.is_dir() {
        let names = |dir: &Path| {
            fs::read_dir(dir)?
                .map(|e| e.map(|file| file.file_name()))
                .collect::<std::io::Result<std::collections::BTreeSet<_>>>()
        };
        let entries = names(left)?;
        if entries != names(right)? {
            return Err(format!("different entries in {}", right.display()).into());
        }
        for name in entries {
            compare(&left.join(&name), &right.join(&name))?
        }
    } else if fs::read(left)? != fs::read(right)? {
        return Err(format!("source mismatch for {}", right.display()).into());
    }
    Ok(())
}

pub fn verify(archive: Option<PathBuf>) -> Result<()> {
    let archive = archive
        .or_else(cached_archive)
        .filter(|p| p.is_file())
        .ok_or("Run cargo fetch --locked in Zuse or pass the serde_json 1.0.157 .crate file.")?;
    checksum(
        &archive,
        "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc",
    )?;
    let work = temporary("json")?;
    println!("Test files retained in {}", work.display());
    run(Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(&work))?;
    let src = work.join("serde_json-1.0.157");
    for patch in [
        "zuse-research/zjson/strings.patch",
        "zuse-research/zjson/inline.patch",
    ] {
        run(Command::new("git")
            .arg("apply")
            .arg(Path::new(patch).canonicalize()?)
            .current_dir(&src))?;
    }
    checksum(
        &src.join("src/read.rs"),
        "0d5cda5bd58ae97ffad9ec87a6fa1647ee8f43c2a439216d23a4e9d010ad7556",
    )?;
    for file in ["src", "build.rs", "LICENSE-MIT", "LICENSE-APACHE"] {
        compare(
            &src.join(file),
            &Path::new("zuse-research/zjson/parser").join(file),
        )?;
    }
    let cargo = |dir: &Path| {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(dir)
            .env("CARGO_TARGET_DIR", work.join("target"))
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_PROFILE_TEST_DEBUG", "0");
        cmd
    };
    let fixture = |name: &str, manifest: &str, source: &str, filename: &str| -> Result<PathBuf> {
        let dir = work.join(name);
        fs::create_dir(&dir)?;
        fs::write(dir.join("Cargo.toml"), manifest)?;
        fs::copy(
            Path::new("docs/benchmarks/typed").join(source),
            dir.join(filename),
        )?;
        Ok(dir)
    };
    if env::var_os("ZUSE_JSON_MIRI").as_deref() == Some("1".as_ref()) {
        let dir = fixture("miri", MIRI, "miri.rs", "main.rs")?;
        return run(cargo(&dir)
            .env("MIRIFLAGS", "-Zmiri-strict-provenance")
            .args(["+nightly", "miri", "run"]));
    }
    for args in [
        &["test", "--locked", "--tests"][..],
        &["test", "--locked", "--doc"],
        &["test", "--locked", "--tests", "--all-features"],
        &[
            "check",
            "--locked",
            "--lib",
            "--no-default-features",
            "--features",
            "alloc",
        ],
    ] {
        run(cargo(&src).args(args))?;
    }
    let dir = fixture("stream", STREAM, "stream.rs", "stream.rs")?;
    run(cargo(&dir).args(["run", "--release"]))?;
    run(cargo(&dir).args(["run", "--release", "--locked", "--features", "extended"]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unexpected_hash() {
        assert!(checksum(Path::new(env!("CARGO_MANIFEST_PATH")), "bad").is_err());
    }
}
