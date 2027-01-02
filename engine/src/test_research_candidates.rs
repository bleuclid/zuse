use super::*;
#[test]
fn research_without_operation() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let src = root.join("src");
    fs::create_dir(&src)?;
    fs::write(src.join("a.rs"), "v.sort_by_key(key); v.truncate(5);")?;
    fs::write(src.join("b.rs"), "let s = n.to_string();")?;
    fs::write(src.join("tests.rs"), "serde_json::from_slice(data)")?;
    let hits = candidates(root, &json!({"location":"src/b.rs:1"}), None)?;
    let ids: Vec<_> = hits
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["decimal", "integer-sort", "page"]);
    assert_eq!(
        candidates(root, &V::Null, Some(&["src/b.rs".into()]))?
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(!INSTRUCTION.is_empty());
    Ok(())
}

#[test]
fn research_scans_reorganized_library() -> Result<()> {
    let d = tempfile::tempdir()?;
    let src = d.path().join("zuse-research/src");
    fs::create_dir_all(&src)?;
    fs::write(src.join("lib.rs"), "v.truncate(5);")?;
    let hits = candidates(d.path(), &V::Null, None)?;
    assert_eq!(hits[0]["location"], "zuse-research/src/lib.rs:1");
    Ok(())
}
