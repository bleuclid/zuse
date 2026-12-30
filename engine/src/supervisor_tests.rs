//! Exercise the public session path on a temporary Git project.
use super::*;

#[cfg(unix)]
fn emit(output: &str) -> V {
    let mut args = crate::test_child::command("emit");
    args.push(output.to_owned());
    json!(args)
}

#[test]
fn early_exit_never_discards_a_winner() {
    for n in [6, 8, 10, 12] {
        for mask in 0..1usize << n {
            let pairs: Vec<_> = (0..n)
                .map(|i| if mask & (1 << i) == 0 { [1, 2] } else { [2, 1] })
                .collect();
            if judge::score(&pairs, n)["passed"] == true {
                for k in (2..n).step_by(2) {
                    let wins = pairs[..k].iter().filter(|p| p[0] > p[1]).count();
                    assert!((wins + n - k) * 4 >= n * 3)
                }
            }
        }
    }
}
#[test]
fn invalid_research_and_delayed_plans_fail() {
    for entry in [
        json!({"mcp":"cmd"}),
        json!({"algorithm_research":true}),
        json!({"fusion":true,"serial_cycles":2}),
        json!({"registry_trials":true}),
        json!({"hardware_profile":"yes"}),
        json!({"planner":"random"}),
    ] {
        let mut cfg = entry;
        assert!(team::configure(&mut cfg).is_err());
    }
    let mut cfg = json!({"planner":"explorer"});
    team::configure(&mut cfg).unwrap();
    assert_eq!(cfg["planner"], "zuse-engine");
}
#[cfg(unix)]
fn fixture() -> Result<(tempfile::TempDir, PathBuf, V)> {
    let temp = tempfile::tempdir()?;
    let app = temp.path().join("demo");
    fs::create_dir_all(app.join("src"))?;
    fs::write(
        app.join("Cargo.toml"),
        "[package]\nname='demo'\nversion='0.1.0'\n",
    )?;
    fs::write(app.join("src/main.rs"), "fn main() {}")?;
    fs::write(app.join("level"), "baseline")?;
    git(&app, &["init", "-q"])?;
    git(&app, &["add", "."])?;
    git(&app, &["commit", "-qm", "base"])?;
    let p = json!({"source":"fixture","bottlenecks":[{"id":"sort","share_pct":80,"location":"src/main.rs:1","resource":"cpu","evidence":"fixture"}]});
    let success = crate::test_child::command("success");
    let mut cfg = json!({
        "build": success, "test": success, "profile": emit(&p.to_string()),
        "agents": 2, "cycles": 1, "pairs": 6, "frozen": ["level"]
    });
    for k in ["train", "validation", "final"] {
        cfg[k] = emit(k);
    }
    Ok((temp, app, cfg))
}
#[test]
#[cfg(unix)]
fn plan_checks_and_frozen_paths() -> Result<()> {
    let (tmp, app, cfg) = fixture()?;
    let out = tmp.path().join("trial");
    let s = start(cfg, &app, &out, false)?;
    assert_eq!(s["phase"], "plan");
    let file = tmp.path().join("plan.json");
    for (cycle, a, b, target) in [
        (0, "a", "b", "sort"),
        (1, "A", " a ", "sort"),
        (1, "a", "b", "bogus"),
        (1, "a", "b", "sort"),
    ] {
        let plan = json!({"cycle":cycle,"champion":s["champion"],"assignments":[{"target":target,"method":a},{"target":target,"method":b}]});
        fs::write(&file, plan.to_string())?;
        let result = resume(&out, "plan", file.to_str());
        if result.is_ok() {
            assert_eq!((cycle, a, b, target), (1, "a", "b", "sort"))
        } else {
            assert_ne!((cycle, a, b, target), (1, "a", "b", "sort"))
        }
    }
    fs::write(out.join("c1-e1/level"), "edit")?;
    fs::write(out.join("c1-e2/src/main.rs"), "fn main(){ }")?;
    let state = resume(&out, "judge", None)?;
    assert_eq!(state["history"][0]["experiments"][0]["decision"], "failed");
    assert_eq!(
        state["history"][0]["experiments"][1]["train"]["planned_pairs"],
        6
    );
    assert_eq!(fs::read_to_string(app.join("level"))?, "baseline");
    let _ = resume(&out, "finish", None)?;
    assert!(resume(&out, "finish", None).is_err());
    assert_eq!(
        read(&out.join("ZUSE-CHECKLIST.json"))?["cycle_evidence"]["cycles"][0]["trials"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    Ok(())
}
#[test]
#[cfg(unix)]
fn automatic_workers_run_in_isolated_checkouts() -> Result<()> {
    let (tmp, app, mut cfg) = fixture()?;
    let out = tmp.path().join("auto");
    let plan = json!({
        "cycle": 1, "champion": rev(&app)?,
        "assignments": [
            {"target":"sort","method":"one"},
            {"target":"sort","method":"two"}
        ]
    });
    let mut supervisor = crate::test_child::command("supervisor");
    supervisor.push(plan.to_string());
    cfg["supervisor"] = json!(supervisor);
    cfg["worker"] = json!(crate::test_child::command("worker"));
    let state = start(cfg, &app, &out, true)?;
    assert_eq!(
        state["history"][0]["experiments"][1]["decision"],
        "duplicate"
    );
    assert_eq!(state["phase"], "done");
    assert!(resume(&out, "auto", None).is_err());
    Ok(())
}
#[test]
#[cfg(unix)]
fn configuration_and_lock_guards() -> Result<()> {
    let (tmp, app, cfg) = fixture()?;
    let out = tmp.path().join("test");
    start(cfg, &app, &out, false)?;
    let guard = lock(&out)?;
    assert!(resume(&out, "status", None).is_err());
    drop(guard);
    let mut cfg = read(&out.join("config.json"))?;
    cfg["train"] = emit("modified");
    fs::write(out.join("config.json"), cfg.to_string())?;
    assert!(resume(&out, "finish", None).is_err());
    Ok(())
}
