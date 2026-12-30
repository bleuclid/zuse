use super::*;
#[test]
fn bundled_catalog() -> Result<()> {
    assert_eq!(catalog::entries().as_object().unwrap().len(), 151);
    let row = json!({"operation":"hash-map"});
    let advice = portfolio::advise(&mut catalog::offline, &row, "", &[], &[]);
    assert!(!arr(&advice["benchmarks"]["rows"]).is_empty());
    assert!(catalog::brief(&hosted::research("hash-map", false)?).contains("hashbrown"));
    assert!(catalog::offline("search_functions", json!({"query":"hash map"}))?.contains(".rs:"));
    Ok(())
}
#[test]
fn private_input() -> Result<()> {
    assert!(hosted::research("local function or code", true)?.is_null());
    Ok(())
}
#[test]
fn hosted_filter() -> Result<()> {
    let mut hit = hosted::research("hash-map", false)?;
    let reply="rustc-hash-extra 2.0.1 | 4 dependents | MIT\n  unrelated\nrustc-hash 2.1.5 | 8 dependents | MIT\n  hash table";
    hit["live"] = json!({"search_crates":reply});
    let existing = BTreeMap::new();
    let rows = registry::hosted_candidate(&hit, &existing);
    assert_eq!(arr(&rows["candidates"]).len(), 1);
    assert_eq!(rows["candidates"][0]["name"], "rustc-hash");
    assert_eq!(
        registry::hosted_candidate(&hit, &BTreeMap::from([("rustc-hash".into(), json!("2"))]))
            ["candidates"],
        json!([])
    );
    hit["live"]["search_crates"] = json!(reply.replace("MIT", "MIT | yanked"));
    assert_eq!(
        registry::hosted_candidate(&hit, &existing)["candidates"],
        json!([])
    );
    Ok(())
}

#[test]
fn profile_selects_each_hotspot_and_resets_untrusted_hints() -> Result<()> {
    let project = tempfile::tempdir()?;
    let mut job = json!({"target":"rank","profile":{"bottlenecks":[
    {"id":"rank","location":"lib.rs::rank","operation":"percentiles","share_pct":55,
    "registry":{"candidates":[{"name":"untrusted"}]}},
    {"id":"scan","location":"lib.rs::read","operation":"multi-search","share_pct":27}
 ]},"history":[{"experiments":[{"target":"rank","decision":"rejected"}]}]});
    enrich(&mut job, &json!({}), project.path())?;
    assert_eq!(job["research"]["operation"], "statistics-summary");
    assert_eq!(job["research"]["source"], "bundled");
    assert!(job["registry"].is_null());
    assert_eq!(
        job["profile"]["bottlenecks"][1]["portfolio"]["operations"][0],
        "multi-search"
    );
    assert_ne!(
        job["portfolio"]["suggested"],
        job["portfolio"]["alternatives"][0]
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn local_wire_keeps_source_in_stdin() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let args = crate::test_child::command("mcp");
    assert_eq!(
        catalog::local(
            &args,
            tmp.path(),
            2,
            "find_similar_code",
            json!({"code":"fn private_function() {}"})
        )?,
        "sample"
    );
    Ok(())
}
