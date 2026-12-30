//! Compare two release CLIs on the same source and synthetic hotspot lists.
//! Run from the Zuse checkout. Inputs and commands are local only.
use serde_json::{json, Value};
use std::{env, error::Error, fs, path::Path, process::Command, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn sample(exe: &Path, input: &Path, config: &Path) -> Result<(u64, Vec<u8>)> {
    let mut cmd = Command::new(exe);
    cmd.args(["research", "profile", "engine"])
        .arg(input)
        .arg(config);
    let begin = Instant::now();
    let out = cmd.output()?;
    let ns = begin.elapsed().as_nanos().try_into()?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string().into());
    }
    Ok((ns, out.stdout))
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [before, after] = args.as_slice() else {
        return Err("expected BEFORE_BINARY AFTER_BINARY".into());
    };
    let executables = [Path::new(before), Path::new(after)];
    let dir = tempfile::tempdir()?;
    let config = dir.path().join("offline.json");
    fs::write(&config, "{}")?;
    let mut results = json!({});
    for (phase, ops) in [
        ("train", &["hash-map", "byte-search", "comparison-sort"][..]),
        ("validation", &["top-k-selection", "integer-parsing"][..]),
        (
            "final",
            &[
                "json-typed",
                "multi-pattern-search",
                "line-reading",
                "deduplication",
            ][..],
        ),
    ] {
        let rows: Vec<Value> = ops
            .iter()
            .map(|op| {
                json!({
                    "id":op,"operation":op,"location":"src/scan.rs:104","resource":"cpu",
                    "share_pct":100./ops.len() as f64,"evidence":"synthetic lookup workload"
                })
            })
            .collect();
        let file = dir.path().join(format!("{phase}.json"));
        fs::write(&file, serde_json::to_vec(&json!({"bottlenecks":rows}))?)?;
        let (_, expected) = sample(executables[0], &file, &config)?;
        if sample(executables[1], &file, &config)?.1 != expected {
            return Err("warmup mismatch".into());
        }
        let mut pairs = [[0u64; 2]; 10];
        for (i, pair) in pairs.iter_mut().enumerate() {
            for j in [i % 2, 1 - i % 2] {
                let (ns, out) = sample(executables[j], &file, &config)?;
                if out != expected {
                    return Err("result mismatch".into());
                }
                pair[j] = ns;
            }
        }
        let mut speeds = pairs.map(|[a, b]| a as f64 / b as f64);
        speeds.sort_by(f64::total_cmp);
        results[phase] = json!({"topics":ops,"pairs_ns":pairs,"wins":speeds.iter().filter(|&&s|s>1.).count(),
            "median_speedup":(speeds[4]+speeds[5])/2.,"stdout_bytes":expected.len()});
    }
    println!("{}", serde_json::to_string_pretty(&results)?);
    Ok(())
}
