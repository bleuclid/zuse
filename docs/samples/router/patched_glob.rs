// Prepare a verified private copy without editing the registry or fixture manifests.
use std::{
    env,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};

const SHA256: &str = "e4eba85ea1d0a966a983acd07deee566e67395d2d96b6fb39e62b5a833f1eb0b";

fn archive() -> io::Result<PathBuf> {
    let cargo = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")))
        .ok_or_else(|| io::Error::other("set CARGO_HOME or HOME"))?;
    for registry in fs::read_dir(cargo.join("registry/cache"))? {
        let path = registry?.path().join("glob-0.3.4.crate");
        if !path.is_file() {
            continue;
        }
        let digest = Command::new("sha256sum")
            .stdin(File::open(&path)?)
            .output()
            .or_else(|e| {
                if e.kind() == io::ErrorKind::NotFound {
                    Command::new("shasum")
                        .args(["-a", "256"])
                        .stdin(File::open(&path)?)
                        .output()
                } else {
                    Err(e)
                }
            })?;
        if digest.status.success()
            && String::from_utf8_lossy(&digest.stdout)
                .split_whitespace()
                .next()
                == Some(SHA256)
        {
            return Ok(path);
        }
    }
    Err(io::Error::other(
        "no verified glob 0.3.4 archive found in Cargo cache",
    ))
}

pub fn prepare(root: &Path) -> io::Result<PathBuf> {
    let archive = archive()?;
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let tmp = env::temp_dir().join(format!("zuse-glob-{}-{id}", process::id()));
    let mut dir = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut dir, 0o700);
    dir.create(&tmp)?;
    eprintln!("Source and manifest scratch {}", tmp.display());
    crate::support::run(
        Command::new("tar")
            .arg("xf")
            .arg(archive)
            .arg("-C")
            .arg(&tmp),
    )?;
    for patch in ["01-match.patch", "02-terminal.patch"] {
        crate::support::run(
            Command::new("patch")
                .current_dir(tmp.join("glob-0.3.4"))
                .arg("-p1")
                .stdin(File::open(root.join("zuse-toolkit/zglob").join(patch))?),
        )?;
    }
    Ok(tmp)
}

pub fn root() -> PathBuf {
    env::var_os("ZUSE_ROOT")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../../../.."))
}
