//! Check the local allocation timings against the archived suite checksum.
use super::*;
use serde_json::Value;

pub fn run() -> Result<()> {
    let root = Path::new("docs/samples/record-reuse/alloc");
    let run: Value = serde_json::from_slice(&fs::read(root.join("results.json"))?)?;
    let full: Value = serde_json::from_slice(&fs::read(root.join("full.json"))?)?;
    let reference = fs::read_to_string("docs/samples/selected-six-first/ec2/alloc.jsonl")?;
    let recorded: Value = serde_json::from_str(reference.lines().next().ok_or("empty archive")?)?;
    assert!(full["checksum"].is_string() && full["checksum"] == recorded["checksum"]);
    assert_eq!(run["features"], "reuse");
    assert_eq!(run["policy"], "paired-v2");
    let stages = run["timings"].as_array().ok_or("missing timings")?;
    assert_eq!(stages.len(), 2);
    for (name, stage) in [
        ("screen", &stages[0]),
        ("confirm", &stages[1]),
        ("full", &full),
    ] {
        let pairs: Vec<[u64; 2]> = serde_json::from_value(stage["paired_ns"].clone())?;
        assert_eq!(pairs.len(), if name == "full" { 12 } else { 10 });
        assert!(pairs.iter().all(|[a, b]| *a > 0 && *b > 0));
        let wins = pairs.iter().filter(|[a, b]| a > b).count();
        let ratio = median(pairs.iter().map(|[a, b]| *a as f64 / *b as f64).collect());
        if name != "full" {
            assert_eq!(stage["stage"], name);
            assert_eq!(stage["passed"], true);
            assert_eq!(stage["wins"], wins);
            assert!(
                (ratio - stage["median_speedup"].as_f64().ok_or("missing ratio")?).abs() < 1e-10
            );
        }
        let ms = |i: usize| median(pairs.iter().map(|pair| pair[i] as f64).collect()) / 1e6;
        println!(
            "{name} {ratio:.4}x {wins}/{} {:.2} ms {:.2} ms",
            pairs.len(),
            ms(0),
            ms(1)
        );
    }
    Ok(())
}
