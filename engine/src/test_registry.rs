use super::*;
#[test]
fn discovery() -> Result<()> {
    let mut call = |_: &str, _: V| {
        Ok("fresh-one 1.2.3 | 4 dependents | MIT\n  Sort keys\nold 2.3.4 | 90 dependents | MIT\n  Known\n".into())
    };
    let hits = registry::discover(
        &mut call,
        &["keys".into()],
        &json!({"benchmarks":{"rows":[{"crate":"fresh-one","operation":"sort"}]}}),
        &json!({}),
        &BTreeMap::from([("old".into(), V::Null)]),
    );
    assert_eq!(arr(&hits["candidates"]).len(), 1);
    assert_eq!(arr(&hits["candidates"][0]["evidence"]).len(), 2);
    assert_eq!(
        registry::resolve(&mut call, "fresh-one")?["version"],
        "1.2.3"
    );
    assert!(registry::resolve(&mut call, "fresh").is_err());
    for (k, v) in [
        ("../other", "1.2.3"),
        ("x", "*"),
        ("x", "1.0.0\"\nother=\"*"),
    ] {
        assert!(fetch(&json!({"name":k,"version":v})).is_err())
    }
    Ok(())
}
#[test]
fn unranked() -> Result<()> {
    let mut call = |tool: &str, _: V| {
        if tool == "search_crates" {
            Err("no results".into())
        } else {
            Ok("crate    version  dependents  license\nrare    1.0.2  0  MIT".into())
        }
    };
    assert_eq!(registry::resolve(&mut call, "rare")?["version"], "1.0.2");
    assert!(registry::resolve(&mut call, "rarer").is_err());
    Ok(())
}
#[test]
fn alias() -> Result<()> {
    let manifest = "[workspace.dependencies]\nx={package=\"name\",version=\"=1.2.3\"}";
    assert_eq!(registry::direct(manifest)?["name"], "=1.2.3");
    assert!(registry::direct("[dependencies]\nx={path=\".\",version=\"=1.2.3\"}")?.is_empty());
    let hit = json!({"name":"name","version":"1.2.3"});
    assert!(check_trial(&hit, "", manifest)?);
    assert!(!check_trial(&hit, manifest, manifest)?);
    Ok(())
}

#[test]
fn workspace_and_member_changes() -> Result<()> {
    let before = tempfile::tempdir()?;
    let after = tempfile::tempdir()?;
    let old = before.path();
    let new = after.path();
    fs::create_dir(old.join("removed"))?;
    fs::create_dir(new.join("added"))?;
    fs::write(old.join("Cargo.toml"), "[workspace.dependencies]\nfoo='1'")?;
    fs::write(
        new.join("Cargo.toml"),
        "[workspace.dependencies]\nfoo='=1.2.3'",
    )?;
    fs::write(old.join("removed/Cargo.toml"), "[dependencies]\nold='1'")?;
    fs::write(new.join("added/Cargo.toml"),"[dependencies]\nfast={package='bar',version='=2.3.4'}\n[target.'cfg(unix)'.dependencies]\nslow={package='bar',version='2'}")?;
    let paths = [
        "Cargo.toml",
        "added/Cargo.toml",
        "removed/Cargo.toml",
        "src/lib.rs",
    ]
    .map(PathBuf::from);
    let hit = json!({"name":"bar","version":"2.3.4"});
    let result = changes(old, new, &paths, Some(&hit))?;
    assert_eq!(result["manifest"], "added/Cargo.toml");
    let deps = &result["dependencies"];
    assert_eq!(deps["removed/Cargo.toml"]["dependencies/old"], "removed");
    assert_eq!(deps["added/Cargo.toml"]["dependencies/fast"], "added");
    assert_eq!(deps["Cargo.toml"]["workspace/dependencies/foo"], "modified");
    let root_hit = json!({"name":"foo","version":"1.2.3"});
    assert_eq!(
        changes(old, new, &paths, Some(&root_hit))?["manifest"],
        "Cargo.toml"
    );
    assert!(changes(old, new, &paths[1..], Some(&root_hit)).is_err());
    assert!(changes(old, new, &[], Some(&hit)).is_err());
    assert!(changes(old, new, &paths, None)?["manifest"].is_null());
    assert!(changes(old, new, &["../Cargo.toml".into()], None).is_err());
    assert!(changes(old, new, &[new.join("Cargo.toml")], None).is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn reject_manifest_symlinks() -> Result<()> {
    let before = tempfile::tempdir()?;
    let after = tempfile::tempdir()?;
    std::os::unix::fs::symlink(before.path(), after.path().join("member"))?;
    assert!(changes(
        before.path(),
        after.path(),
        &["member/Cargo.toml".into()],
        None
    )
    .is_err());
    std::os::unix::fs::symlink(before.path().join("other"), after.path().join("Cargo.toml"))?;
    assert!(changes(before.path(), after.path(), &["Cargo.toml".into()], None).is_err());
    Ok(())
}
