use super::*;
#[test]
fn bounds() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let app = tmp.path().join("app");
    fs::create_dir(&app)?;
    fs::write(tmp.path().join("test.rs"), "fn other() {}")?;
    let f = "fn one() {\n println!(\"}\");\n}";
    fs::write(app.join("a.rs"), format!("{f}\nfn two() {{}}"))?;
    assert_eq!(retrieval::source_at(&app, "a.rs:2").as_deref(), Some(f));
    assert_eq!(
        retrieval::source_at(&app, "a.rs::two").as_deref(),
        Some("fn two() {}")
    );
    for loc in ["../test.rs:1", "a.rs:99", "a.rs:0"] {
        assert!(retrieval::source_at(&app, loc).is_none())
    }
    Ok(())
}
#[test]
fn queries() {
    let row = json!({"location":"src/graph.rs::visit","evidence":"distance to neighbors"});
    let code = "fn visit(heap: Heap) {}";
    assert_eq!(
        retrieval::queries(&row, code, "", 0)[0],
        "shortest path dijkstra"
    );
    assert_ne!(
        retrieval::queries(&row, code, "", 2)[0],
        "shortest path dijkstra"
    );
    assert!(retrieval::queries(&json!({"location":"src/main.rs:1"}), "", "", 0).is_empty());
}
#[test]
fn structural() {
    let reply = "~70% (shape) demo@1.0.0 src/lib.rs:7\n  fn solve() {}\n";
    assert_eq!(hits(reply, "", true)[0]["similarity"], 70);
    for bad in ["~10%", "~0%"] {
        assert!(hits(&reply.replace("~70%", bad), "", true).is_empty())
    }
    assert!(hits(&reply.replace("src/", "../"), "", true).is_empty());
}
#[test]
fn source() {
    let row = json!({"location":"src/main.rs:1","query":"polygon fill"});
    for (header, ok) in [
        ("demo@1.2.0 (sha256 verified)", true),
        ("other@1.2.0 (sha256 verified)", false),
        ("demo@1.2.0 (unverified)", false),
    ] {
        let mut call = |tool: &str, _: V| {
            Ok(match tool {
                "read_source" => format!("{header}\nfn polygon_fill() {{ BODY }}"),
                "search_functions" => "demo@1.2.0 src/lib.rs:12\n  fn polygon_fill()\n".into(),
                _ => String::new(),
            })
        };
        let trace = |call: &mut Ask, read| {
            retrieval::retrieve(call, &row, "", &["polygon fill".into()], &json!({}), read)
        };
        assert!(!arr(&trace(&mut call, false)["tools"]).contains(&json!("read_source")));
        let result = trace(&mut call, true);
        assert_eq!(result["source_verified"], ok);
        assert_eq!(s(&result["brief"]).contains("BODY"), ok);
    }
}
#[test]
fn no_server() {
    let trace = retrieval::retrieve(
        &mut |_, _| Err("unavailable".into()),
        &json!({}),
        "fn parse() {}",
        &["parse".into()],
        &json!({}),
        false,
    );
    assert_eq!(trace["errors"], trace["tools"]);
    assert_eq!(trace["brief"], "");
}

#[test]
fn mixed_source_encodings() -> Result<()> {
    let dir = tempfile::tempdir()?;
    for (file, name) in [
        ("first.rs", "scan"),
        ("測試.rs", "café"),
        ("last.rs", "rank"),
    ] {
        let function = format!("fn {name}() {{ /* }} */ }}");
        fs::write(dir.path().join(file), &function)?;
        for suffix in [format!("::{name}"), ":1:2".to_string()] {
            assert_eq!(
                retrieval::source_at(dir.path(), &format!("{file}{suffix}")),
                Some(function.clone())
            );
        }
    }
    assert_eq!(clip("aλb", 2), "aλ");
    Ok(())
}

#[test]
fn location_suffix_is_checked_in_full() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let source = "fn scan() {}";
    fs::write(dir.path().join("a.rs.rs"), source)?;
    for suffix in [":000000001:004", "::scan"] {
        let loc = format!("a.rs.rs{suffix}");
        assert_eq!(
            retrieval::source_at(dir.path(), &loc).as_deref(),
            Some(source)
        );
    }
    for suffix in [":1:", ":1:2:3", ":0000000001", "::scan!", "::", ":1\n"] {
        let loc = format!("a.rs.rs{suffix}");
        assert_eq!(retrieval::source_at(dir.path(), &loc), None, "{loc}");
    }
    Ok(())
}
