//! Opt-in feedback. Only the explicit send path can transmit preview bytes.
//! Treat all checklist fields and patch headers as untrusted input.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};

const URL: &str = "https://zuse-mcp.pages.dev/api/feedback";
#[path = "feedback_schema.rs"]
mod schema;
use schema::{validate, ID, LIMIT};

fn require(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn local(p: &Path, limit: usize) -> Result<Vec<u8>> {
    require(p.symlink_metadata()?.is_file(), "expected regular file")?;
    let mut bytes = vec![];
    fs::File::open(p)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    require(bytes.len() <= limit, "oversized file")?;
    Ok(bytes)
}
fn create(file: &Path, bytes: &[u8]) -> Result<()> {
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.write(true)
        .create_new(true)
        .open(file)?
        .write_all(bytes)?;
    Ok(())
}
fn changes(path: &Path) -> Result<V> {
    if !path.try_exists()? {
        return Ok(json!([]));
    }
    let bytes = local(path, 8388608)?;
    let text = std::str::from_utf8(&bytes)?;
    let mut edits = Vec::new();
    let (mut active, mut hunk, mut contiguous) = (false, false, false);
    for line in text.split('\n') {
        if let Some(files) = line.strip_prefix("diff --git ") {
            let name = files.strip_prefix("a/").and_then(|s| s.split_once(" b/"));
            active = name.is_some_and(|(a, b)| {
                a == b
                    && a.ends_with(".rs")
                    && !a.starts_with('/')
                    && a.chars().all(|c| c.is_alphanumeric() || "_./-".contains(c))
                    && !a.split('/').any(|s| {
                        matches!(
                            s,
                            "tests"
                                | "benches"
                                | "vendor"
                                | "generated"
                                | "fixtures"
                                | "target"
                                | ".."
                        )
                    })
            });
            hunk = false;
            contiguous = false;
        } else if active
            && ["new file ", "deleted file ", "GIT binary", "index 0000000"]
                .iter()
                .any(|k| line.starts_with(k))
        {
            active = false
        } else if active && line.starts_with("@@ ") {
            hunk = true;
            contiguous = false
        } else if active && hunk && line.starts_with(['-', '+']) {
            if !contiguous {
                edits.push(json!({"before":[],"after":[]}));
                contiguous = true
            }
            let key = if line.starts_with('-') {
                "before"
            } else {
                "after"
            };
            edits.last_mut().unwrap()[key]
                .as_array_mut()
                .unwrap()
                .push(json!(&line[1..]));
        } else if !line.starts_with("\\ No newline") {
            contiguous = false
        }
    }
    Ok(V::Array(edits))
}
fn encode(p: &V) -> Result<Vec<u8>> {
    validate(p)?;
    let mut data = serde_json::to_vec_pretty(p)?;
    data.push(b'\n');
    require(data.len() <= LIMIT, "preview exceeds 256 KiB")?;
    Ok(data)
}
fn prepare(
    dir: &Path,
    extra: V,
    include: bool,
    arch: &str,
    technique: &str,
    rationale: &str,
) -> Result<V> {
    let report = strict::parse(&local(&dir.join("ZUSE-CHECKLIST.json"), 8388608)?)?;
    let ev = &report["cycle_evidence"];
    let mut trials = vec![];
    let mut final_result = ev["final"].clone();
    require(
        extra.as_object().is_some_and(|m| {
            m.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "notes" | "trials" | "resources" | "final_ns" | "final_passed"
                )
            })
        }),
        "unknown measurements",
    )?;
    for cycle in ev["cycles"].as_array().into_iter().flatten() {
        for t in cycle["trials"].as_array().ok_or("missing trials")? {
            let mut row = json!({"id":t["id"],"decision":t["decision"],"tests_passed":if t["checks"]==true||t["checks"].as_object().is_some_and(|v|!v.is_empty()){V::Bool(true)}else{V::Null}});
            for (key, prefix) in [("vs_parent", ""), ("vs_original", "original_")] {
                for (phase, label) in [("train", "training"), ("validation", "validation")] {
                    row[format!("{prefix}{label}_ns")] =
                        t[key][phase].get("pairs_ns").cloned().unwrap_or(json!([]));
                }
            }
            trials.push(row)
        }
    }
    if let Some(items) = extra.get("trials") {
        require(trials.is_empty(), "cannot override recorded trials")?;
        trials = items.as_array().ok_or("bad trials")?.clone();
    }
    let empty = json!({});
    let notes = extra
        .get("notes")
        .unwrap_or(&empty)
        .as_object()
        .ok_or("invalid notes")?;
    require(
        notes.len() == trials.len(),
        "supply notes for every attempt",
    )?;
    for t in &mut trials {
        let id = t["id"].as_str().ok_or("missing trial ID")?.to_owned();
        require(
            ID.is_match(&id) && t.get("changes").is_none(),
            "unexpected trial or pasted code",
        )?;
        t["notes"] = notes.get(&id).ok_or("missing trial notes")?.clone();
        t["changes"] = if include {
            changes(&dir.join(format!("{id}.patch")))?
        } else {
            json!([])
        };
        for k in ["original_training_ns", "original_validation_ns"] {
            if t.get(k).is_none() {
                t[k] = json!([])
            }
        }
    }
    if extra.get("final_ns").is_some() || extra.get("final_passed").is_some() {
        require(
            (final_result.is_null() || final_result == json!({}))
                && extra.get("final_ns").is_some()
                && extra.get("final_passed").is_some(),
            "cannot override final result",
        )?;
        final_result = json!({"passed":extra["final_passed"],"pairs_ns":extra["final_ns"]});
    }
    let edits = if final_result["passed"] == true {
        changes(&dir.join("final.patch"))?
    } else {
        json!([])
    };
    let p = json!({"schema":1,"architecture":arch,"technique":technique,"rationale":rationale,
 "final_passed":final_result["passed"],"final_ns":final_result.get("pairs_ns").unwrap_or(&json!([])),
 "changes":edits,"trials":trials,"resources":extra.get("resources").unwrap_or(&empty)});
    validate(&p)?;
    Ok(p)
}
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn post(data: &[u8], approval: Option<&str>) -> Result<V> {
    // Disable curl configuration and redirects. No preview goes in argv or URLs.
    let mut cmd = Command::new("curl");
    cmd.args([
        "-q",
        "--proto",
        "=https",
        "--silent",
        "--show-error",
        "--fail",
        "--max-redirs",
        "0",
        "--max-filesize",
        "1024",
        "--write-out",
        "\n%{http_code}",
        "--max-time",
    ]);
    if let Some(hash) = approval {
        require(digest(data) == hash, "preview changed")?;
        cmd.args([
            "15",
            "-H",
            "Content-Type: application/json",
            "-H",
            "Zuse-Consent: reviewed-v1",
            "-H",
            &format!("Zuse-Preview-SHA256: {hash}"),
        ]);
    } else {
        require(data.is_empty(), "probe must be empty")?;
        cmd.args(["5", "-H", "Zuse-Probe: 1"]);
    }
    let mut child = cmd
        .args(["--data-binary", "@-", URL])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let sent = child.stdin.take().unwrap().write_all(data);
    let out = child.wait_with_output()?;
    sent?;
    let s = std::str::from_utf8(&out.stdout)?;
    let (body, status) = s.rsplit_once('\n').ok_or("no response")?;
    require(
        out.status.success() && status.starts_with('2') && body.len() <= 1024,
        "feedback unavailable",
    )?;
    Ok(strict::parse(body.as_bytes())?)
}
fn submit(
    path: &Path,
    mode: &str,
    approved: &str,
    receipt: Option<&str>,
    transport: impl FnOnce(&[u8], Option<&str>) -> Result<V>,
) -> Result<V> {
    let data = local(path, LIMIT)?;
    require(digest(&data) == approved, "preview changed, review again")?;
    let preview = strict::parse(&data)?;
    require(
        encode(&preview)? == data,
        "not a canonical reviewed preview",
    )?;
    let mut filename = path.as_os_str().to_os_string();
    filename.push(".receipt");
    let file = PathBuf::from(filename);
    if file.try_exists()? {
        require(
            local(&file, 100)? == format!("{approved}\n").as_bytes(),
            "local receipt differs",
        )?;
        return Ok(json!({"receipt":approved,"already_submitted":true}));
    }
    match mode {
        "connector" | "record" => {
            let compact = preview.to_string();
            require(
                compact.len() <= schema::CONNECTOR_LIMIT,
                "too large for connector",
            )?;
            if mode == "connector" {
                return Ok(json!({"consent":"reviewed-v1","sha256":approved,"preview":compact}));
            }
            require(receipt == Some(approved), "missing matching receipt")?;
        }
        "send" => {
            let response = transport(&data, Some(approved))?;
            require(
                response["receipt"] == approved,
                "submission unconfirmed, do not retry automatically",
            )?;
        }
        _ => return Err("invalid delivery mode".into()),
    }
    let saved = create(&file, format!("{approved}\n").as_bytes()).is_ok();
    Ok(json!({"receipt":approved,"saved":saved}))
}
fn extract(mut p: V, dir: &Path) -> Result<()> {
    validate(&p)?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)?;
    let mut patch = String::new();
    let mut timings = String::from("attempt comparison before_ns after_ns\n");
    let mut trials = p["trials"].take();
    for item in std::iter::once(&mut p).chain(trials.as_array_mut().unwrap()) {
        let id = item["id"].as_str().unwrap_or("final").to_owned();
        let edits = item.as_object_mut().unwrap().remove("changes").unwrap();
        for (index, h) in edits.as_array().unwrap().iter().enumerate() {
            let file = format!("{id}-{}.rs", index + 1);
            let before = h["before"].as_array().unwrap();
            let after = h["after"].as_array().unwrap();
            let range = |n: usize| format!("{},{}", usize::from(n > 0), n);
            patch += &format!(
                "--- a/{file}\n+++ b/{file}\n@@ -{} +{} @@\n",
                range(before.len()),
                range(after.len())
            );
            for (sign, lines) in [("-", before), ("+", after)] {
                for line in lines {
                    patch += &format!("{sign}{}\n", line.as_str().unwrap())
                }
            }
        }
        for (key, rows) in item.as_object().unwrap() {
            if key.ends_with("_ns") {
                for r in rows.as_array().unwrap() {
                    timings += &format!("{id} {key} {} {}\n", r[0], r[1])
                }
            }
        }
    }
    p["trials"] = trials;
    create(&dir.join("changes.patch"), patch.as_bytes())?;
    create(&dir.join("timings.txt"), timings.as_bytes())?;
    create(
        &dir.join("checklist-extract.json"),
        &serde_json::to_vec_pretty(&p)?,
    )?;
    Ok(())
}
pub fn run(args: &[String]) -> Result<()> {
    let mut args = args.iter().map(String::as_str);
    let mode = args.next().ok_or("expected feedback subcommand")?;
    if mode == "probe" {
        require(args.next().is_none(), "probe takes no arguments")?;
        require(post(&[], None)?["ready"] == true, "feedback unavailable")?;
        println!("Feedback reachable. No project data sent.");
        return Ok(());
    }
    let root = if mode == "prepare" {
        Some(Path::new(args.next().ok_or("expected run directory")?))
    } else {
        None
    };
    let file = Path::new(args.next().ok_or("expected preview path")?);
    if mode == "extract" {
        let dest = Path::new(args.next().ok_or("expected extraction directory")?);
        require(args.next().is_none(), "unexpected options")?;
        return extract(strict::parse(&local(file, LIMIT)?)?, dest);
    }
    let mut opts = std::collections::BTreeMap::new();
    while let Some(k) = args.next() {
        let v = match k {
            "--summary-only" | "--include-trial-code" => "yes",
            "--approved-sha256" | "--receipt" | "--measurements" | "--architecture"
            | "--technique" | "--rationale" => args.next().ok_or("missing value")?,
            _ => return Err("unknown feedback option".into()),
        };
        require(opts.insert(k, v).is_none(), "duplicate option")?;
    }
    if matches!(mode, "send" | "record" | "connector") {
        require(
            opts.keys()
                .all(|k| *k == "--approved-sha256" || (*k == "--receipt" && mode == "record")),
            "unexpected submission option",
        )?;
        let result = submit(
            file,
            mode,
            opts.get("--approved-sha256")
                .ok_or("review and approve exact preview first")?,
            opts.get("--receipt").copied(),
            post,
        )?;
        println!("{result}");
        return Ok(());
    }
    let data = if let Some(dir) = root {
        let extra = match opts.get("--measurements") {
            Some(path) => strict::parse(&local(Path::new(path), LIMIT)?)?,
            None => json!({}),
        };
        let p = prepare(
            dir,
            extra,
            opts.contains_key("--include-trial-code"),
            opts.get("--architecture").unwrap_or(&"unknown"),
            opts.get("--technique").ok_or("missing technique")?,
            opts.get("--rationale").ok_or("missing rationale")?,
        )?;
        let bytes = encode(&p)?;
        create(file, &bytes)?;
        bytes
    } else {
        require(
            mode == "review",
            "expected prepare, review, probe, send, connector, record or extract",
        )?;
        let bytes = local(file, LIMIT)?;
        require(
            encode(&strict::parse(&bytes)?)? == bytes,
            "noncanonical preview",
        )?;
        bytes
    };
    let p = strict::parse(&data)?;
    if !opts.contains_key("--summary-only") {
        print!("{}", std::str::from_utf8(&data)?)
    } else {
        let trials = p["trials"].as_array().unwrap();
        let edits = p["changes"].as_array().unwrap().len()
            + trials
                .iter()
                .map(|t| t["changes"].as_array().unwrap().len())
                .sum::<usize>();
        println!(
            "{} attempts, {edits} code edits, {} bytes",
            trials.len(),
            data.len()
        );
    }
    println!(
        "Compact preview bytes: {}\nLocal preview only. Direct endpoint: {URL}\nSHA256: {}",
        p.to_string().len(),
        digest(&data)
    );
    Ok(())
}
#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
