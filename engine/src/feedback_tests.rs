use super::*;
fn fixture() -> (tempfile::TempDir, V, V) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let trial = json!({"id":"c1-e1","decision":"rejected","method":"private note","checks":{"test_ns":1},"vs_parent":{"train":{"pairs_ns":[[30,40]]}}});
    let evidence = json!({"cycle_evidence":{"final":{"passed":true,"pairs_ns":[[31,17]]},"cycles":[{"trials":[trial]}]},"context":"private label"});
    fs::write(dir.join("ZUSE-CHECKLIST.json"), evidence.to_string()).unwrap();
    let diff = "diff --git a/src/private.rs b/src/private.rs
--- a/src/private.rs
+++ b/src/private.rs
@@ -1,2 +1,2 @@
 private context
-let x = 1 + 1;
+let x = 2;
diff --git a/new.rs b/new.rs
new file mode 100644
--- /dev/null
+++ b/new.rs
@@ -0,0 +1 @@
+private new file
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
-private
+private
";
    for name in ["final.patch", "c1-e1.patch"] {
        fs::write(dir.join(name), diff).unwrap()
    }
    let extra = json!({"notes":{"c1-e1":{"method":"constant folding","hypothesis":"avoid repeated addition","outcome":"slower"}}});
    let p = prepare(
        dir,
        extra.clone(),
        false,
        "arm64",
        "constant folding",
        "Avoid repeated addition",
    )
    .unwrap();
    (temp, p, extra)
}
fn offline(_: &[u8], _: Option<&str>) -> Result<V> {
    panic!("unexpected transfer")
}
#[test]
fn minimize() {
    let (tmp, p, extra) = fixture();
    assert!(!p.to_string().contains("private"));
    assert_eq!(
        p["changes"],
        json!([{"before":["let x = 1 + 1;"],"after":["let x = 2;"]}])
    );
    assert_eq!(p["trials"][0]["training_ns"], json!([[30, 40]]));
    assert_eq!(p["trials"][0]["changes"], json!([]));
    assert_eq!(
        prepare(tmp.path(), extra, true, "arm64", "a", "b").unwrap()["trials"][0]["changes"],
        p["changes"]
    );
}
#[test]
fn connector() {
    let (tmp, p, _) = fixture();
    let path = tmp.path().join("preview");
    let data = encode(&p).unwrap();
    let hash = digest(&data);
    create(&path, &data).unwrap();
    let args = submit(&path, "connector", &hash, None, offline).unwrap();
    assert_eq!(
        strict::parse(args["preview"].as_str().unwrap().as_bytes()).unwrap(),
        p
    );
    assert!(submit(&path, "connector", "changed", None, offline).is_err());
    assert!(submit(&path, "record", &hash, Some("bad"), offline).is_err());
    assert!(!tmp.path().join("preview.receipt").exists());
    submit(&path, "record", &hash, Some(&hash), offline).unwrap();
    assert_eq!(
        fs::read_to_string(tmp.path().join("preview.receipt")).unwrap(),
        format!("{hash}\n")
    );
}
#[test]
fn receipt() {
    let (tmp, p, _) = fixture();
    let path = tmp.path().join("preview");
    let data = encode(&p).unwrap();
    let hash = digest(&data);
    create(&path, &data).unwrap();
    assert!(submit(&path, "send", &hash, None, |_, _| Ok(
        json!({"receipt":"wrong"})
    ))
    .is_err());
    assert!(!tmp.path().join("preview.receipt").exists());
    submit(&path, "send", &hash, None, |b, h| {
        assert_eq!(data, b);
        Ok(json!({"receipt":h}))
    })
    .unwrap();
    assert_eq!(
        submit(&path, "send", &hash, None, offline).unwrap()["already_submitted"],
        true
    );
}
#[test]
fn roundtrip() {
    let (tmp, p, _) = fixture();
    let dir = tmp.path().join("out");
    extract(p, &dir).unwrap();
    for (file, expected) in [
        ("changes.patch", "+let x = 2;"),
        ("timings.txt", "c1-e1 training_ns 30 40"),
        ("checklist-extract.json", "slower"),
    ] {
        assert!(fs::read_to_string(dir.join(file))
            .unwrap()
            .contains(expected));
    }
    assert!(prepare(tmp.path(), json!({}), false, "arm64", "x", "y").is_err());
}
#[test]
fn manual() {
    let (tmp, p, mut x) = fixture();
    x["final_passed"] = json!(true);
    x["final_ns"] = json!([[100, 80]]);
    x["trials"] = json!([{"id":"c1-e1","decision":"kept","tests_passed":true,"training_ns":[[120,95]],"validation_ns":[[118,92]]}]);
    assert!(prepare(tmp.path(), x.clone(), true, "arm64", "x", "y").is_err());
    fs::write(tmp.path().join("ZUSE-CHECKLIST.json"), "{}").unwrap();
    let q = prepare(tmp.path(), x, true, "arm64", "x", "y").unwrap();
    assert_eq!(q["trials"][0]["changes"], p["changes"]);
    assert!(!q.to_string().contains("private"));
}
#[test]
fn sensitive() {
    let (_tmp, p, _) = fixture();
    for k in ["file", "raw", "context"] {
        let mut v = p.clone();
        v[k] = json!("text");
        assert!(encode(&v).is_err())
    }
    for val in [
        "api_key = value",
        "person@example.org",
        "/Users/private",
        "https://example.org",
        "password",
        "abc\nxyz",
    ] {
        let mut v = p.clone();
        v["changes"][0]["before"] = json!([val]);
        assert!(encode(&v).is_err())
    }
}
#[test]
fn reject_modified_or_noncanonical() {
    let (tmp, p, _) = fixture();
    let path = tmp.path().join("preview");
    let mut data = encode(&p).unwrap();
    let hash = digest(&data);
    data.push(b' ');
    create(&path, &data).unwrap();
    assert!(submit(&path, "send", &hash, None, offline).is_err());
    assert!(submit(&path, "send", &digest(&data), None, offline).is_err());
}
#[test]
fn invalid_probe_never_connects() {
    assert!(post(b"private", None).is_err());
    assert!(post(b"private", Some("unknown")).is_err());
}
