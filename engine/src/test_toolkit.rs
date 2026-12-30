use super::*;
#[test]
fn toolkit_without_operation() -> Result<()> {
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
