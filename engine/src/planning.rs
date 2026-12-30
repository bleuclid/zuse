//! Allocate the available proposal budget across measured hotspots.
use super::*;
const CORE:&str="Optimize whole-application release time. Identify the repeated unit of work. Consider a representation or algorithm that eliminates a pass, allocation, comparison or inner loop. Allow compatible Cargo implementations and coarse parallelism. Check measured source hints against the actual workload. Preserve ordering, errors and all observable results. Never specialize to fixtures.";
#[path = "study.rs"]
mod evidence;
#[path = "fusion.rs"]
mod fusion;
#[path = "guided.rs"]
mod guided;
#[path = "thread_policy.rs"]
mod thread_policy;
pub(crate) use evidence::{hardware, study};
pub(crate) use fusion::excerpts;
pub(crate) use thread_policy::check;
fn rows(value: &V) -> &[V] {
    value.as_array().map_or(&[], Vec::as_slice)
}
fn jobs(cycle: &V) -> &[V] {
    cycle["experiments"]
        .as_array()
        .map_or_else(|| std::slice::from_ref(cycle), Vec::as_slice)
}
fn gain(j: &V) -> f64 {
    j["gain"].as_f64().unwrap_or_else(|| {
        j["train"]["median_speedup"]
            .as_f64()
            .unwrap_or(0.)
            .min(j["validation"]["median_speedup"].as_f64().unwrap_or(0.))
    })
}
fn id(v: &V) -> &str {
    v["id"].as_str().unwrap_or_default()
}
pub fn options(state: &V) -> V {
    let mut out = json!({});
    let Some(last) = rows(&state["history"]).last() else {
        return out;
    };
    for j in jobs(last) {
        let depth = j["depth"].as_u64().unwrap_or(0);
        let results = j.get("vs_parent").unwrap_or(j);
        if j["decision"] == "rejected"
            && j["parent"] == state["champion"]
            && gain(j) >= 0.9
            && depth < 2
            && !id(j).is_empty()
            && j["commit"].is_string()
            && j.get("vs_parent")
                .is_none_or(|v| v.as_object().is_some_and(|m| m.len() == 2))
            && ["train", "validation"]
                .iter()
                .all(|k| results[*k].is_object() && results[*k]["stopped_early"] != true)
        {
            out[id(j)] = json!({"commit":j["commit"],"depth":depth+1,"target":j["target"],"method":j["method"]});
        }
    }
    out
}
struct Plan<'a> {
    state: &'a V,
    hot: &'a [V],
    history: Vec<&'a V>,
    options: V,
    agents: usize,
    slots: usize,
}
impl<'a> Plan<'a> {
    fn tried(&self, target: &str, method: &str) -> bool {
        self.history.iter().any(|j| {
            j["parent"] == self.state["champion"]
                && j["target"] == target
                && j["method"]
                    .as_str()
                    .is_some_and(|m| m.eq_ignore_ascii_case(method))
        })
    }
    fn fresh(&self, row: &'a V) -> impl Iterator<Item = &'a V> + '_ {
        rows(&row["registry"]["candidates"])
            .iter()
            .filter(move |hit| {
                !self
                    .history
                    .iter()
                    .any(|j| j["target"] == row["id"] && j["registry_trial"]["name"] == hit["name"])
            })
    }
    fn portfolio(&self) -> Vec<V> {
        let mut ranked = Vec::new();
        for row in self.hot {
            let target = id(row);
            let mut choices = vec![];
            for j in &self.history {
                let origin = id(j);
                if self.options[origin]["target"] == target {
                    choices.push(json!({"target":target,"explore_from":origin,"sources":[origin],"method":format!("Complete the near miss {origin} by removing its remaining overhead")}));
                }
            }
            for hit in self.fresh(row) {
                let (Some(name), Some(version)) = (hit["name"].as_str(), hit["version"].as_str())
                else {
                    continue;
                };
                let method = format!("Benchmark {name} ={version} at the measured call site");
                if !self.tried(target, &method) {
                    choices.push(json!({"target":target,"method":method,"crate":name}));
                    break;
                }
            }
            let p = &row["portfolio"];
            let mut seen = std::collections::BTreeSet::new();
            for method in std::iter::once(&p["suggested"])
                .chain(rows(&p["alternatives"]))
                .filter_map(V::as_str)
            {
                if seen.insert(method) && !self.tried(target, method) {
                    choices.push(json!({"target":target,"method":method}));
                }
            }
            if self.agents == 1
                && choices.len() > 1
                && choices[0]["crate"].is_string()
                && self
                    .history
                    .iter()
                    .rev()
                    .find(|j| j["target"] == target)
                    .is_some_and(|j| j["registry_trial"].is_object())
            {
                choices.swap(0, 1)
            }
            if ranked.is_empty() && choices.is_empty() {
                return vec![];
            }
            for (i, job) in choices.into_iter().enumerate() {
                ranked.push((
                    row["share_pct"].as_f64().unwrap_or_default() / (1 + i) as f64,
                    job,
                ))
            }
        }
        rank(ranked, self.agents)
    }
    fn sequential(&self) -> Vec<V> {
        let target = id(&self.hot[0]);
        let extras = self.portfolio();
        let mut main = json!({"target":target,"method":CORE});
        let mut method = CORE.to_owned();
        let branch = self
            .history
            .iter()
            .filter(|j| j["target"] == target && self.options[id(j)].is_object())
            .max_by(|a, b| gain(a).total_cmp(&gain(b)));
        if let Some(j) = branch {
            let origin = id(j);
            main["sources"] = json!([origin]);
            main["explore_from"] = json!(origin);
            method += &format!(" Build on {origin} and remove its remaining overhead.");
        } else if let Some(j) = self.history.last() {
            method += &match j["decision"].as_str() {
                Some("failed" | "blocked" | "unchanged" | "duplicate") => {
                    format!(" Review the failure of {} before editing.", id(j))
                }
                Some("champion") => {
                    " Reprofile the new winner and remove the largest remaining cost.".into()
                }
                _ => format!(" Challenge the main design assumption after {}.", id(j)),
            };
        }
        if self.slots == 1
            && branch.is_none()
            && extras.first().is_some_and(|t| t["crate"].is_string())
        {
            main = extras[0].clone();
            method += &format!(" {}", main["method"].as_str().unwrap_or_default());
        }
        main["method"] = json!(method);
        let mut tasks = vec![main];
        for extra in extras {
            if tasks.len() >= self.slots {
                break;
            }
            if extra["explore_from"].is_string()
                && extra["explore_from"] == tasks[0]["explore_from"]
            {
                continue;
            }
            tasks.push(extra)
        }
        tasks
    }
}
fn rank(mut jobs: Vec<(f64, V)>, capacity: usize) -> Vec<V> {
    jobs.sort_by(|a, b| b.0.total_cmp(&a.0));
    jobs.into_iter().take(capacity).map(|(_, j)| j).collect()
}
pub fn propose(state: &V) -> Result<V> {
    let cfg = &state["config"];
    let agents = cfg["agents"].as_u64().unwrap_or(1) as usize;
    let history: Vec<_> = rows(&state["history"]).iter().flat_map(jobs).collect();
    let slots = agents.min(
        (cfg["proposal_limit"].as_u64().unwrap_or(u64::MAX) as usize).saturating_sub(history.len()),
    );
    if slots == 0 {
        return Ok(json!({"stop":"Proposal limit reached"}));
    }
    let profile = &state["profile"];
    let hot = rows(&profile["bottlenecks"]);
    if hot.is_empty() {
        return Ok(json!({"stop":"No measured bottleneck"}));
    }
    let cycle = profile["cycle"].as_u64().ok_or("missing cycle")?;
    let plan = Plan {
        state,
        hot,
        history,
        options: options(state),
        agents,
        slots,
    };
    let planner = cfg["planner"].as_str().unwrap_or(if cfg["fusion"] == true {
        "fusion"
    } else {
        "zuse-engine"
    });
    let mut tasks = match planner {
        "fusion" => fusion::propose(&plan),
        "portfolio" => plan.portfolio(),
        "zuse-engine" | "explorer" => plan.sequential(),
        _ => return Err("invalid planner".into()),
    };
    tasks.truncate(slots);
    if tasks.is_empty() {
        return Ok(json!({"stop":"No untested strategy remains for the leading hotspot"}));
    }
    let delay = cfg["serial_cycles"].as_u64().unwrap_or(0);
    let rule = thread_policy::instruction(cycle, delay);
    if !rule.is_empty() {
        for task in &mut tasks {
            let mut method = task["method"].as_str().ok_or("missing method")?.to_string();
            if cycle <= delay {
                method = method.replace(" and coarse parallelism", "")
            }
            task["method"] = json!(format!("{method} {rule}"));
        }
    }
    Ok(json!({"champion":state["champion"],"cycle":cycle,"assignments":tasks}))
}
pub fn run(args: &[String]) -> Result<V> {
    match args{
 [cmd,path] if cmd=="guided"=>guided::run(Path::new(path)),
 [cmd,path] if cmd=="propose"=>propose(&read(Path::new(path))?),
 [cmd,path] if cmd=="options"=>Ok(options(&read(Path::new(path))?)),
 [cmd,cfg,folder,baseline] if cmd=="hardware"=>hardware(&read(Path::new(cfg))?,Path::new(folder),&read(Path::new(baseline))?),
 [cmd,root,state,sources @ ..] if cmd=="excerpts"=>excerpts(Path::new(root),&read(Path::new(state))?,&json!(sources)),
 [cmd,cycle,delay,path,deps @ ..] if cmd=="check"=>{check(cycle.parse()?,delay.parse()?,&fs::read_to_string(path)?,deps)?;Ok(json!({"passed":true}))}
 _=>Err("planning propose STATE | options STATE | guided CONFIG | hardware CONFIG FOLDER BASELINE | excerpts ROOT STATE [IDS...] | check CYCLE DELAY ADDED_LINES [DEPS...]".into())
 }
}
#[cfg(test)]
#[path = "test_study.rs"]
mod evidence_tests;
#[cfg(test)]
#[path = "test_fusion.rs"]
mod fusion_tests;
#[cfg(test)]
#[path = "test_planning.rs"]
mod tests;
