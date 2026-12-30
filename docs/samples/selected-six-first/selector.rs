//! Replay the original and paired-v2 build selectors from recorded samples.
use super::*;
fn feature(v: &Value) -> Result<&str> {
    match v.get("features").ok_or("missing build features")? {
        Value::Null => Ok("static"),
        f => Ok(f.as_str().ok_or("invalid features")?),
    }
}
pub fn selected(root: &Path, name: &str, rows: &Rows, v2: bool, out: &mut String) -> Result<()> {
    let hash = |arm: usize| &rows[arm][0]["sha256"];
    if name != "alloc" {
        assert_eq!(hash(3), hash(4));
    }
    let mut choice = 1;
    if matches!(name, "aosoa" | "generics") {
        for arm in 2..6 {
            assert_eq!(hash(arm), hash(1));
        }
    } else {
        let pick: Value =
            serde_json::from_slice(&fs::read(root.join(format!("pick-{name}/results.json")))?)?;
        let timings = pick["timings"].as_array().ok_or("missing timings")?;
        if v2 {
            assert_eq!(pick["policy"], "paired-v2");
            let screens: Vec<_> = timings
                .iter()
                .filter(|t| t["stage"] == "screen")
                .map(|t| t["candidate"].as_u64().unwrap())
                .collect();
            assert_eq!(screens, if name == "alloc" { vec![1, 2] } else { vec![1] });
        }
        let (mut best, mut peak) = (0, 1.);
        for (index, t) in timings.iter().enumerate() {
            let pairs: Vec<[u64; 2]> = serde_json::from_value(t["paired_ns"].clone())?;
            assert_eq!(pairs.len(), 10);
            assert!(pairs.iter().all(|[a, b]| *a > 0 && *b > 0));
            let wins = pairs.iter().filter(|[a, b]| a > b).count();
            let ratios: Vec<_> = pairs.iter().map(|[a, b]| *a as f64 / *b as f64).collect();
            let consistent = (0..2).all(|offset| {
                ratios
                    .iter()
                    .skip(offset)
                    .step_by(2)
                    .filter(|&&x| x >= 1.0025)
                    .count()
                    >= 3
            });
            let speed = median(ratios);
            let passed =
                (speed >= 1.03 && wins >= 8) || (v2 && speed >= 1.005 && wins >= 9 && consistent);
            assert_eq!(t["passed"], passed);
            assert_eq!(t["wins"], wins);
            assert!((speed - t["median_speedup"].as_f64().unwrap()).abs() < 1e-8);
            let candidate = t["candidate"].as_u64().ok_or("missing candidate")? as usize;
            let stage = t["stage"].as_str().ok_or("missing stage")?;
            if stage == "screen" {
                if passed && speed > peak {
                    best = candidate;
                    peak = speed;
                }
            } else {
                assert_eq!(index + 1, timings.len());
                assert_eq!(stage, "confirm");
                assert_eq!(candidate, best);
                if !passed {
                    best = 0;
                }
            }
            writeln!(
                out,
                "{name} {} {stage} {speed:.4} {wins}",
                feature(&pick["builds"][candidate])?
            )?;
        }
        assert!(best == 0 || timings.last().unwrap()["stage"] == "confirm");
        assert_eq!(pick["selected"], best);
        let selected = feature(&pick)?;
        assert_eq!(selected, feature(&pick["builds"][best])?);
        choice = match selected {
            "static" => 1,
            "direct" => 3,
            "reuse" => 4,
            _ => return Err("invalid feature".into()),
        };
    }
    assert_eq!(hash(5), hash(choice));
    assert!(rows
        .iter()
        .flatten()
        .all(|r| r["choice"] == SELECTED[choice]));
    writeln!(out, "{name} selected {}", SELECTED[choice])?;
    Ok(())
}
