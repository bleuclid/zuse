//! Reconstruct input priorities from all six matched runs.
use super::*;
fn topic(t: &str) -> Result<(&'static str, &'static str)> {
    Ok(match t {
        "sort" => (
            "Sorting · Clustered byte rows",
            "zuse::phase3::append_sorted_bytes",
        ),
        "utf8" => (
            "Text · Short ASCII validation",
            "zuse::phase3::verify_field",
        ),
        "decimal" => (
            "Text · Decimal lines with LF",
            "zuse::phase3::append_u32_lines",
        ),
        "search" => (
            "Text · Reusable boolean dictionary",
            "zuse::phase3::AdaptiveSet",
        ),
        _ => return Err("unknown topic".into()),
    })
}
fn control(c: &str) -> Result<&'static str> {
    Ok(match c {
        "aho" => "aho-corasick",
        "packed" => "aho-corasick packed",
        "daachorse" => "daachorse",
        "delimiter" => "memchr delimiter scan",
        "finders" => "memchr Finder list",
        "itoap" => "itoap",
        "smooth" => "smoothutf8",
        "guarded" => "Zuse guarded UTF-8 control",
        "guard" => "Rust ASCII guard",
        "ps_basic" => "ps-simdutf8 basic",
        "ps_compat" => "ps-simdutf8 compat",
        "tpt" => "tpt-simd-text",
        "simd_basic" => "simdutf8 basic",
        "simd_compat" => "simdutf8 compat",
        "tessera" => "tessera-order",
        "voracious" => "voracious_radix_sort",
        "blazing" => "blazing-radix",
        _ => return Err("unknown control".into()),
    })
}
#[derive(Default)]
struct Samples {
    ids: BTreeSet<(usize, u64)>,
    controls: BTreeSet<&'static str>,
    passed: usize,
    ratios: Vec<f64>,
}
pub(super) fn profiles() -> Result<V> {
    let mut groups = BTreeMap::<String, Samples>::new();
    for (run, text) in [
        include_str!("../../docs/benchmarks/phase-three/results.csv"),
        include_str!("../../docs/benchmarks/phase-three/repeat/results.csv"),
    ]
    .iter()
    .enumerate()
    {
        let mut lines = text.lines();
        if lines.next() != Some("topic,seed,case,patterns,control,ratio,wins,rounds") {
            return Err("unexpected profile header".into());
        }
        for line in lines {
            let [name, seed, case, patterns, base, ratio, wins, rounds]: [&str; 8] = line
                .split(',')
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| "invalid phase-three columns")?;
            let mut key = format!("{name}/{case}");
            if !patterns.is_empty() {
                key.push('/');
                key.push_str(patterns)
            }
            let g = groups.entry(key).or_default();
            let (ratio, wins, rounds) = (
                ratio.parse::<f64>()?,
                wins.parse::<u32>()?,
                rounds.parse::<u32>()?,
            );
            if !ratio.is_finite()
                || ratio <= 0.
                || wins > rounds
                || rounds < 6
                || !g.ids.insert((run, seed.parse()?))
            {
                return Err("invalid paired measurement".into());
            }
            g.controls.insert(control(base)?);
            g.ratios.push(ratio);
            if ratio >= 1.03 && 4 * u64::from(wins) >= 3 * u64::from(rounds) {
                g.passed += 1
            }
        }
    }
    if groups.len() != 92 {
        return Err("unexpected profile count".into());
    }
    let mut results = json!({});
    for (key, mut g) in groups {
        if g.ids.len() != 6 || g.ids.iter().map(|v| v.1).collect::<BTreeSet<_>>().len() != 3 {
            return Err(format!("incomplete samples for {key}").into());
        }
        let id = key.split('/').next().unwrap();
        let (name, candidate) = topic(id)?;
        g.ratios.sort_by(f64::total_cmp);
        results[&key] = json!({"workload":name,"candidate":candidate,"runtime":format!("zuse::routing::{id}"),"feature":"phase3","action":if g.passed==6{"benchmark_candidate"}else{"prefer_control"},"controls":g.controls,"passed":g.passed,"runs":6,"range":[g.ratios[0],g.ratios[5]]});
    }
    Ok(results)
}
