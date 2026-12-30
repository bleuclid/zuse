//! Screen thread limits and a prebuilt profile-guided executable.
use super::*;
use std::{collections::BTreeMap, process::Command, time::Duration};
#[derive(PartialEq)]
struct Build {
    path: PathBuf,
    threads: Option<u8>,
}
impl Build {
    fn timed(&self, args: &[String]) -> Result<(Vec<u8>, u64)> {
        let mut cmd = Command::new(&self.path);
        cmd.args(args)
            .current_dir(self.path.parent().ok_or("missing executable parent")?);
        if let Some(n) = self.threads {
            cmd.env("RAYON_NUM_THREADS", n.to_string());
        }
        judge::measure_command(&mut cmd, Duration::from_secs(60))
    }
    fn reference(&self, args: &[String]) -> Result<Vec<u8>> {
        let data = self.timed(args)?.0;
        if self.timed(args)?.0 != data {
            return Err("unstable output".into());
        }
        Ok(data)
    }
    fn compare(&self, new: &Build, args: &[String], count: usize, expected: &[u8]) -> Result<V> {
        let mut timings = vec![];
        for i in 0..count {
            let mut ns = [0u64; 2];
            for k in [i % 2, 1 - i % 2] {
                let (output, elapsed) = [self, new][k].timed(args)?;
                if output != expected {
                    return Err("output mismatch".into());
                }
                ns[k] = elapsed;
            }
            timings.push(ns)
        }
        let score = judge::score(&timings, count);
        Ok(json!({"timings":timings,"ratio":score["median_speedup"],"wins":score["wins"]}))
    }
}
fn floor(scores: &V) -> f64 {
    rows(scores)
        .iter()
        .map(|v| v["ratio"].as_f64().unwrap_or(0.))
        .fold(f64::INFINITY, f64::min)
}
fn qualifies(scores: &V) -> bool {
    rows(scores).len() == 2
        && rows(scores).iter().all(|s| {
            rows(&s["timings"]).len() == 10
                && s["ratio"].as_f64().unwrap_or(0.) >= 1.03
                && s["wins"].as_u64().unwrap_or(0) >= 8
        })
}
fn select(names: &[String], mut compare: impl FnMut(&str, &str, usize) -> Result<V>) -> V {
    let mut test = |row: &mut V, phases: [&str; 2], count| -> V {
        let mut scores = vec![];
        for phase in phases {
            match compare(id(row), phase, count) {
                Ok(s) => scores.push(s),
                Err(e) => {
                    row["error"] = json!(e.to_string().chars().take(200).collect::<String>());
                    return json!([]);
                }
            }
        }
        json!(scores)
    };
    let mut trials: Vec<_> = names
        .iter()
        .map(|name| {
            let mut row = json!({"id":name});
            row["screen"] = test(&mut row, ["train", "scale"], 3);
            row
        })
        .collect();
    let mut ranking: Vec<_> = (0..trials.len())
        .filter(|&i| !rows(&trials[i]["screen"]).is_empty())
        .collect();
    ranking.sort_by(|&a, &b| floor(&trials[b]["screen"]).total_cmp(&floor(&trials[a]["screen"])));
    let mut best = 1.;
    let mut choice = "default".to_owned();
    for i in ranking.into_iter().take(2) {
        let row = &mut trials[i];
        let scores = test(row, ["train", "validation"], 10);
        if qualifies(&scores) && floor(&scores) > best {
            choice = id(row).into();
            best = floor(&scores)
        }
        row["verification"] = scores;
    }
    json!({"choice":choice,"minimum":best,"trials":trials})
}
fn candidates(rayon: bool) -> Vec<Option<u8>> {
    if rayon {
        vec![None, Some(1), Some(2), Some(4), Some(6)]
    } else {
        vec![None]
    }
}
pub(super) fn run(path: &Path) -> Result<V> {
    let cfg = read(path)?;
    let dir = path.parent().ok_or("expected config file")?;
    let mut inputs: BTreeMap<_, Vec<String>> = BTreeMap::new();
    for phase in ["train", "scale", "validation", "final"] {
        let args: Vec<String> = serde_json::from_value(cfg[phase].clone())?;
        if args.is_empty() || inputs.values().any(|a| a == &args) {
            return Err("use four distinct nonempty argument lists".into());
        }
        inputs.insert(phase, args);
    }
    let rayon = cfg
        .get("rayon")
        .unwrap_or(&V::Bool(false))
        .as_bool()
        .ok_or("expected boolean rayon setting")?;
    let mut names = vec![];
    let mut pool = BTreeMap::new();
    for (key, base) in [("binary", "default"), ("profiled_binary", "pgo")] {
        if key == "profiled_binary" && cfg.get(key).is_none() {
            continue;
        }
        let exe = dir
            .join(cfg[key].as_str().ok_or("missing binary")?)
            .canonicalize()?;
        for threads in candidates(rayon) {
            let name = threads.map_or_else(|| base.to_string(), |n| format!("{base}-{n}"));
            let build = Build {
                path: exe.clone(),
                threads,
            };
            if name != "default" && pool.get("default") != Some(&build) {
                names.push(name.clone())
            }
            pool.insert(name, build);
        }
    }
    let control = &pool["default"];
    let mut refs = BTreeMap::new();
    for phase in ["train", "scale", "validation"] {
        refs.insert(phase, control.reference(&inputs[phase])?);
    }
    let mut result = select(&names, |name, key, n| {
        control.compare(&pool[name], &inputs[key], n, &refs[key])
    });
    result["recommendation"] = json!("default");
    let chosen = &pool[result["choice"].as_str().unwrap()];
    if chosen != control {
        let args = &inputs["final"];
        let score = control.compare(chosen, args, 10, &control.reference(args)?)?;
        if score["ratio"].as_f64().unwrap() >= 1.03 && score["wins"].as_u64().unwrap() >= 8 {
            result["recommendation"] = result["choice"].clone();
        }
        result["final"] = score;
    }
    Ok(result)
}
#[cfg(test)]
#[path = "test_guided.rs"]
mod tests;
