use super::*;
fn query(args: &[&str]) -> Result<V> {
    run(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}
fn rows(v: &V) -> &[V] {
    v.as_array().unwrap()
}
#[test]
fn export() -> Result<()> {
    let bytes = include_str!("../optimizations.json");
    assert_eq!(query(&["--catalog"])?.as_str(), Some(bytes));
    let cat: V = serde_json::from_str(bytes)?;
    let all = query(&["--json"])?;
    assert_eq!(cat["optimizations"], all);
    assert_eq!(cat["policy"]["auto_apply"], false);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for r in rows(&all) {
        for k in [
            "origin",
            "baseline",
            "operation",
            "change",
            "verify",
            "source",
            "check",
            "evidence",
        ] {
            assert!(!r[k].as_str().unwrap().is_empty())
        }
        assert!(!rows(&r["signals"]).is_empty());
        let file = r["source"]
            .as_str()
            .unwrap()
            .split("/blob/main/")
            .nth(1)
            .unwrap()
            .split('#')
            .next()
            .unwrap();
        assert!(root.join(file).is_file(), "{file}");
    }
    assert_eq!(
        rows(&all)
            .iter()
            .map(|r| r["area"].as_str().unwrap())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["algorithms", "build", "crates", "systems"])
    );
    Ok(())
}
#[test]
fn attribution_and_summary() -> Result<()> {
    let all = query(&["--json"])?;
    let summary = query(&["--summary", "--json"])?;
    assert_eq!(
        rows(&summary)
            .iter()
            .map(|r| r["comparisons"].as_u64().unwrap())
            .sum::<u64>(),
        rows(&all).len() as u64
    );
    for g in rows(&summary) {
        let options: Vec<_> = rows(&all)
            .iter()
            .filter(|r| r["operation"] == g["operation"])
            .collect();
        for k in ["origin", "baseline"] {
            assert_eq!(
                options
                    .iter()
                    .map(|r| r[k].as_str().unwrap())
                    .collect::<BTreeSet<_>>(),
                rows(&g[format!("{k}s")])
                    .iter()
                    .map(|r| r.as_str().unwrap())
                    .collect()
            );
        }
    }
    for r in rows(&all) {
        assert!(!r["baseline"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("zuse"));
        if r["method"] == "dependency" {
            assert_eq!(r["origin"], "Third-party")
        }
        if r["method"] == "patch" {
            assert!(r["origin"].as_str().unwrap().starts_with("Zuse"))
        }
    }
    assert!(query(&["--operation", "lz4"])?
        .as_str()
        .unwrap()
        .contains("Baseline"));
    assert!(query(&["--html", "--operation", "lz4"])?
        .as_str()
        .unwrap()
        .contains("Third-party"));
    assert!(query(&["--summary"])?
        .as_str()
        .unwrap()
        .contains("--operation"));
    assert_eq!(
        query(&["--operation", "absent", "--summary", "--json"])?,
        json!([])
    );
    Ok(())
}
#[test]
fn bundles_and_profiles() -> Result<()> {
    let cat: V = serde_json::from_str(include_str!("../optimizations.json"))?;
    assert_eq!(cat["bundles"]["ztext"]["itoa"], "zuse::ztext::itoa");
    for b in cat["bundles"].as_object().unwrap().keys() {
        let found = query(&["--bundle", b, "--json"])?;
        let expected: Vec<_> = rows(&cat["optimizations"])
            .iter()
            .filter(|r| r["bundle"] == *b)
            .cloned()
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(found, V::Array(expected));
        if b == "zsort" {
            assert!(rows(&found).iter().all(|r| r["area"] == "algorithms"))
        }
    }
    let routes = query(&["--profiles", "--json"])?;
    assert_eq!(routes, evidence::profiles()?);
    let data = routes.as_object().unwrap();
    assert_eq!(data.len(), 92);
    assert_eq!(
        data.values()
            .filter(|r| r["action"] == "benchmark_candidate")
            .count(),
        32
    );
    for k in [
        "utf8/variable_ascii",
        "sort/clustered83x11",
        "decimal/round",
        "search/forward/16",
    ] {
        assert_eq!(routes[k]["action"], "benchmark_candidate");
        assert_eq!(routes[k]["passed"], 6);
        assert_eq!(
            routes[k]["runtime"],
            format!("zuse::routing::{}", k.split('/').next().unwrap())
        );
    }
    for k in [
        "utf8/variable_languages",
        "utf8/ascii16",
        "sort/tiny",
        "decimal/full",
        "search/collision/16",
    ] {
        assert_eq!(routes[k]["action"], "prefer_control")
    }
    assert_eq!(
        query(&["--route", "unknown", "--json"])?["unknown"]["action"],
        "keep_original"
    );
    assert!(query(&["--route", "utf8/variable_languages"])?
        .as_str()
        .unwrap()
        .contains("smoothutf8"));
    assert!(query(&["--html"])?
        .as_str()
        .unwrap()
        .contains("sort/clustered83x11"));
    Ok(())
}
#[test]
fn parser_verification() -> Result<()> {
    let route = query(&["--bundle", "zjson-parse", "--json"])?;
    assert_eq!(route[0]["parser_action"], "benchmark_if_compatible");
    assert_eq!(route[0]["signals"], json!(["serde_json::from_slice"]));
    let g = query(&["--summary", "--operation", "typed-json", "--json"])?;
    assert_eq!(g[0]["parser_action"], route[0]["parser_action"]);
    let d = tempfile::tempdir()?;
    let target = d.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    assert_eq!(checklist::parser_action_at(target), "reverify_backend");
    fn copy(src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let e = entry?;
            let p = dst.join(e.file_name());
            if e.file_type()?.is_dir() {
                copy(&e.path(), &p)?;
            } else {
                fs::copy(e.path(), p)?;
            }
        }
        Ok(())
    }
    for f in [
        "Cargo.toml",
        "zuse-research/zjson/parser/Cargo.toml",
        "zuse-research/zjson/parser/build.rs",
    ] {
        fs::create_dir_all(target.join(f).parent().unwrap())?;
        fs::copy(root.join(f), target.join(f))?;
    }
    copy(
        &root.join("zuse-research/zjson/parser/src"),
        &target.join("zuse-research/zjson/parser/src"),
    )?;
    assert_eq!(
        checklist::parser_action_at(target),
        "benchmark_if_compatible"
    );
    fs::write(
        target.join("zuse-research/zjson/parser/build.rs"),
        "fn main() {}",
    )?;
    assert_eq!(checklist::parser_action_at(target), "reverify_backend");
    Ok(())
}
#[test]
fn project_scan() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let dir = root.to_str().unwrap();
    fs::write(root.join("Cargo.toml"), "[workspace]\n")?;
    fs::create_dir(root.join("src"))?;
    fs::create_dir(root.join("target"))?;
    let file = root.join("src/lib.rs");
    fs::write(
        &file,
        "rows.sort_unstable(); let ok=std::str::from_utf8(x).is_ok();",
    )?;
    let found = query(&["--project", dir, "--bundle", "phase3", "--json"])?;
    assert_eq!(
        rows(&found)
            .iter()
            .map(|r| r["operation"].as_str().unwrap())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["byte-sort", "utf8"])
    );
    let before = "fn main(){\nrows.sort_by_key(|r|r.key);\nrows.into_iter().take(10);}";
    fs::write(&file, before)?;
    let hidden = root.join("target/private.rs");
    fs::write(&hidden, "serde_json::from_slice(hidden_data)")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(hidden, root.join("src/link.rs"))?;
    let found = query(&["--project", dir, "--json"])?;
    let groups = query(&["--project", dir, "--summary", "--json"])?;
    let page = rows(&groups)
        .iter()
        .find(|r| r["operation"] == "pagination")
        .unwrap();
    assert_eq!(page["locations"][0]["file"], "src/lib.rs");
    assert!(page.get("profiles").is_none());
    assert_eq!(fs::read_to_string(file)?, before);
    assert!(!root.join("Cargo.lock").exists());
    assert!(!rows(&found).iter().any(|r| r["operation"] == "typed-json"));
    assert!(rows(&found).iter().any(|r| r["area"] == "build"));
    for m in ["std", "dependency", "zuse"] {
        assert!(rows(&found)
            .iter()
            .any(|r| r["operation"] == "pagination" && r["method"] == m))
    }
    assert!(rows(&page["locations"]).iter().any(|h| h["line"] == 2));
    let lock = root.join("Cargo.lock");
    fs::write(
        &lock,
        "[[package]]\nname=\"serde_json\"\nversion=\"1.0.157\"\n",
    )?;
    let paths = query(&["--project", dir, "--query", "typed-json", "--json"])?;
    assert_eq!(rows(&paths).len(), 2);
    assert!(rows(&paths)
        .iter()
        .all(|r| r["locked_versions"] == json!({"serde_json":["1.0.157"]})));
    assert_eq!(
        query(&["--query", "no-such-workload", "--json"])?,
        json!([])
    );
    let locked = query(&["--lock", lock.to_str().unwrap(), "--json"])?;
    assert!(!rows(&locked).is_empty());
    assert!(rows(&locked)
        .iter()
        .all(|r| rows(&r["crates"]).contains(&json!("serde_json"))));
    Ok(())
}

#[test]
fn checklist_and_revalidation() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let path = root.to_str().unwrap();
    let src = root.join("lib.rs");
    fs::write(root.join("Cargo.toml"), "[workspace]\n")?;
    fs::write(&src, "serde_json::from_slice(data); // PRIVATE_SENTINEL")?;
    let mut data = query(&["--project", path, "--checklist"])?;
    let raw = data.to_string();
    assert!(!raw.contains("PRIVATE_SENTINEL") && !raw.contains(path));
    let matches = query(&["--project", path, "--json"])?;
    assert_eq!(
        rows(&matches)
            .iter()
            .filter(|r| r["operation"] == "typed-json")
            .count(),
        2
    );
    assert_eq!(
        data["candidates"].as_object().unwrap().len(),
        rows(&matches).len()
    );
    let file = root.join("report.json");
    let check = |r: &V, rescan: bool| -> Result<bool> {
        fs::write(&file, r.to_string())?;
        let mut args = vec!["--validate-checklist", file.to_str().unwrap()];
        if rescan {
            args.extend(["--project", path]);
        }
        Ok(query(&args)?["complete"] == true)
    };
    assert!(!check(&data, false)?);
    for k in ["context", "areas"] {
        for (name, v) in data[k].as_object_mut().unwrap() {
            *v = json!(format!("example {name}"));
        }
    }
    for k in [
        "final_checks",
        "tradeoffs",
        "fast_reference",
        "runtime_comparison",
    ] {
        data[k] = json!(format!("measured {k}"));
    }
    data["recommendation"] = json!({"verdict":"keep","reason":"fits memory limit"});
    for (k, trial) in [("peak_memory", "cache"), ("clean_build_time", "units")] {
        data["additional"][trial] =
            json!({"status":"rejected","reason":"slower","training":"10 to 11 ms"});
        data["resources"][k] = json!({"trial":trial,"measurements":"no gain"});
    }
    for v in data["candidates"].as_object_mut().unwrap().values_mut() {
        *v = json!({"status":"inapplicable","reason":"outside operation"});
    }
    data["additional"]["custom"] = json!({"status":"kept","reason":"less work"});
    assert!(!check(&data, false)?);
    data["additional"]["custom"] = json!({"status":"kept","reason":"less work","tests":"passed","training":"12 to 10 ms","confirmation":"15 to 13 ms"});
    assert!(check(&data, true)?);
    for ptr in [
        "/resources/peak_memory/measurements",
        "/resources/clean_build_time/trial",
        "/recommendation/reason",
        "/runtime_comparison",
    ] {
        let mut broken = data.clone();
        *broken.pointer_mut(ptr).unwrap() = V::Null;
        assert!(!check(&broken, false)?);
    }
    for name in ["missing", "custom"] {
        data["resources"]["peak_memory"]["trial"] = json!(name);
        assert!(!check(&data, false)?);
    }
    data["runtime_ratios"]["training"]["batch"] = json!(1.01);
    for ratio in [json!(0.99999), json!(true), json!(1.0)] {
        data["runtime_ratios"]["confirmation"]["batch"] = ratio.clone();
        assert_eq!(check(&data, false)?, ratio == 1.0);
    }
    for status in ["blocked", "deferred", "invalid"] {
        let mut broken = data.clone();
        broken["additional"]["custom"]["status"] = json!(status);
        assert!(!check(&broken, false)?);
    }
    let mut reused = data.clone();
    reused["context"]["holdout_input"] = data["context"]["training_input"].clone();
    assert!(!check(&reused, false)?);
    fs::write(src, "fn main() {}")?;
    assert!(check(&data, false)?);
    assert!(check(&data, true).is_err());
    let mut missing = data.clone();
    let candidates = missing["candidates"].as_object_mut().unwrap();
    let key = candidates.keys().next().unwrap().clone();
    candidates.remove(&key);
    assert!(!check(&missing, false)?);
    data["scan"] = json!({});
    assert!(check(&data, false).is_err());
    let mut stale: V = serde_json::from_str(&raw)?;
    stale["guide_sha256"] = json!("stale");
    assert!(check(&stale, false).is_err());
    assert!(query(&[
        "--validate-checklist",
        file.to_str().unwrap(),
        "--area",
        "build"
    ])
    .is_err());
    Ok(())
}
