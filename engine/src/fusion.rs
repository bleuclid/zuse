//! Competing optimization lanes and complementary side branches.
use super::*;
fn direction(lane: &str) -> &'static str {
    match lane {
"algorithm"=>"Zuse Engine. Find the algorithmic lower bound. Eliminate the largest repeated computation. Exploit structure, reuse or a different representation. Implement the strongest end-to-end change now. Make the largest safe jump now. Consider algorithmic complexity and end-to-end parallelism together. If several independent stages are expensive, optimize them together. Do not spend this trial on a marginal crate swap.",
"library"=>"MCP specialist. Compare the best directly relevant library or source algorithm with custom code at the actual hot caller. Include conversion and allocation. Use a package only when it serves the dominant computation. Focus on the remaining hot primitive. Identify an exact implementation from the indexed crate leads or Zuse APIs, even beyond preinstalled packages. Actually integrate a compatible candidate if it can win. If nothing fits, derive a specialized implementation from the transferable idea. Never force an incompatible package.",
"native"=>"Zuse specialist. Seek a different solution. Partition independent work using safe parallelism, batch contiguous data or specialize the data layout. Use a local Zuse API where genuinely applicable. Check granularity and deterministic order. Concentrate on throughput across independent units. Work out data dependencies, batch enough work to amortize scheduling and handle deterministic assembly. If sequential dependence is fundamental, improve data locality in the hot loop. Avoid a cosmetic rewrite.",
"combine"=>"Integrator. Start with the fastest verified code. Transfer the strongest complementary idea from another trial, preserving all existing wins. Check actual implementation and contention. If incompatible, improve the largest remaining cost instead. Compare the strongest unretained trial with the current implementation. Transfer only the complementary part onto the champion. If it duplicates current work, optimize a neglected stage with significant absolute cost.",
"challenge"=>"Challenge the current design. Find a genuinely different way to remove the highest cost. Look for work that can be skipped, reusable state or a better complexity class. Change multiple modules together if needed. The other workers are testing parallelism and libraries. Explore a different algorithmic family. Bound work in terms of distinct inputs or changed state, exploit monotonicity or repeated queries, eliminate a phase or inner loop. Do not simply tune constants.",
"finish"=>"Optimize the strongest build. Focus on the remaining bottleneck, including output and serial overhead. Take a specific high-confidence improvement. Do not trade away prior wins. Use the profile and test feedback to identify the remaining serial bottleneck. Prefer eliminating measurable operations per item and reducing memory traffic. Keep improvements that made the current build fast. Repair a failed high-potential candidate if the fix is clear.",
_=>unreachable!(),}
}
fn alternatives(state: &V) -> Vec<&V> {
    let mut selected = vec![];
    for cycle in rows(&state["history"]).iter().rev() {
        for j in jobs(cycle) {
            if matches!(j["decision"].as_str(), Some("qualified" | "rejected"))
                && gain(j) >= 0.9
                && j["commit"] != state["champion"]
            {
                selected.push(j)
            }
        }
        if selected.len() >= 6 {
            break;
        }
    }
    selected.sort_by(|a, b| gain(b).total_cmp(&gain(a)));
    selected.truncate(6);
    selected
}
pub(super) fn propose(plan: &Plan<'_>) -> Vec<V> {
    let cfg = &plan.state["config"];
    let slots = if plan.history.is_empty()
        && cfg["cycles"].as_u64().unwrap_or(1) > 1
        && cfg["patience"].as_u64().unwrap_or(2) > 1
    {
        1
    } else {
        plan.slots
    };
    let eligible = alternatives(plan.state);
    let mut tasks = vec![];
    for row in plan.hot {
        let target = id(row);
        let leads: Vec<_> = eligible
            .iter()
            .filter(|j| j["target"] == target)
            .map(|j| id(j))
            .take(2)
            .collect();
        let prior: Vec<_> = plan
            .history
            .iter()
            .filter(|j| j["target"] == target)
            .map(|j| j["lane"].as_str().unwrap_or_default())
            .collect();
        let mut lanes = vec!["algorithm", "library", "native", "challenge", "finish"];
        if prior == ["algorithm"] {
            lanes = vec!["challenge", "native", "library", "algorithm", "finish"]
        } else if !prior.is_empty() {
            lanes.sort_by_key(|lane| {
                (
                    prior.iter().filter(|l| *l == lane).count(),
                    Some(lane) == prior.last(),
                )
            });
        }
        if !leads.is_empty() {
            lanes.insert(0, "combine")
        }
        let share = row["share_pct"].as_f64().unwrap_or(0.);
        let mut count = 0;
        if let Some(j) = eligible
            .iter()
            .find(|j| j["target"] == target && plan.options[id(j)].is_object())
        {
            let origin = id(j);
            let method=format!("Complete {origin} by removing the remaining overhead. Keep the champion as control.");
            if !plan.tried(target, &method) {
                tasks.push((share,json!({"target":target,"lane":"continue","method":method,"explore_from":origin,"sources":[origin]})));
                count += 1;
                if leads == [origin] {
                    lanes.retain(|lane| *lane != "combine");
                }
            }
        }
        for lane in lanes {
            let mut task = json!({"target":target,"lane":lane});
            let mut method = direction(lane).to_string();
            match lane {
                "combine" => {
                    task["sources"] = json!(leads);
                    method += &format!(" Review {}.", leads.join(", "));
                }
                "library" => {
                    if let Some(hit) = plan.fresh(row).next() {
                        let (Some(name), Some(version)) =
                            (hit["name"].as_str(), hit["version"].as_str())
                        else {
                            continue;
                        };
                        task["crate"] = json!(name);
                        method += &format!(" Test {name} ={version}.");
                    } else if row["research"].is_null()
                        && rows(&row["portfolio"]["benchmarks"]["rows"]).is_empty()
                    {
                        continue;
                    }
                }
                _ => {}
            }
            if !plan.tried(target, &method) {
                task["method"] = json!(method);
                count += 1;
                tasks.push((share / count as f64, task));
            }
        }
        if count == 0 && tasks.is_empty() {
            return vec![];
        }
    }
    rank(tasks, slots)
}
pub(crate) fn excerpts(root: &Path, state: &V, sources: &V) -> Result<V> {
    use std::io::Read;
    let mut selected = vec![];
    for j in alternatives(state) {
        let name = id(j);
        if !rows(sources).contains(&j["id"])
            || name.is_empty()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            continue;
        }
        let path = root.join(format!("{name}.patch"));
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let mut buf = Vec::new();
        fs::File::open(path)?.take(32000).read_to_end(&mut buf)?;
        let mut rust = false;
        let mut added = vec![];
        let text = String::from_utf8_lossy(&buf);
        for line in text.lines() {
            if line.starts_with("diff --git ") {
                rust = false
            } else if line.starts_with("+++ b/") {
                rust = line.ends_with(".rs")
            } else if rust {
                if let Some(body) = line.strip_prefix('+') {
                    added.push(body)
                }
            }
        }
        selected.push(json!({"id":name,"relative_gain":gain(j),"untrusted_rust":added.join("\n").chars().take(2300).collect::<String>()}));
        if selected.len() == 2 {
            break;
        }
    }
    Ok(json!(selected))
}
