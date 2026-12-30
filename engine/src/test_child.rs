//! Build a small real child without libtest banners on its stdout. Keep its
//! binary alive for the test thread, including calls from worker checkouts.
use std::process::Command;

thread_local! {
    static BIN: tempfile::TempDir = {
        let dir = tempfile::tempdir().expect("create fixture directory");
        let status = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .args(["--edition=2021", "src/fixture/main.rs", "-o"])
            .arg(dir.path().join("fixture"))
            .status().expect("start rustc for subprocess fixture");
        assert!(status.success(), "fixture compilation failed");
        dir
    };
}

pub fn command(mode: &str) -> Vec<String> {
    let path = BIN.with(|dir| dir.path().join("fixture").canonicalize().unwrap());
    vec![path.into_os_string().into_string().unwrap(), mode.into()]
}
