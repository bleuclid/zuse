//! Check links, project metadata, published claims and sample reports.
use super::*;
use serde_json::Value;
use std::{
    path::PathBuf,
    process::{Command, Stdio},
};

fn output(program: &str, args: &[&str]) -> Result<Vec<u8>> {
    let result = Command::new(program)
        .args(args)
        .stderr(Stdio::inherit())
        .output()?;
    if !result.status.success() {
        return Err(format!("{program} {} failed with {}", args.join(" "), result.status).into());
    }
    Ok(result.stdout)
}

// Markdown link targets can use percent-encoded UTF-8 bytes.
fn decode(text: &str) -> Result<String> {
    let mut decoded = Vec::new();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let mut hex = || {
                bytes
                    .next()
                    .and_then(|x| (x as char).to_digit(16))
                    .ok_or("invalid percent escape")
            };
            decoded.push((16 * hex()? + hex()?) as u8);
        } else {
            decoded.push(b);
        }
    }
    Ok(String::from_utf8(decoded)?)
}

// The project uses ATX headings. Strip link destinations and punctuation
// before adding GitHub's suffix for duplicate headings.
fn headings(text: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for line in text.lines().filter(|l| l.starts_with('#')) {
        let Some(title) = line.trim_start_matches('#').strip_prefix(' ') else {
            continue;
        };
        let mut title = title
            .to_lowercase()
            .replace("<ins>", "")
            .replace("</ins>", "");
        while let Some(start) = title.find("](") {
            let Some(end) = title[start..].find(')') else {
                break;
            };
            title.replace_range(start..=start + end, "");
        }
        title.retain(|ch| ch.is_alphanumeric() || matches!(ch, '_' | ' ' | '-'));
        let base = title.replace(' ', "-");
        let mut key = base.clone();
        let mut n = 0;
        while ids.contains(&key) {
            n += 1;
            key = format!("{base}-{n}");
        }
        ids.insert(key);
    }
    ids
}

fn validate_links(tracked: &BTreeSet<&str>) -> Result<()> {
    let root = fs::canonicalize(".")?;
    let mut cache = BTreeMap::<PathBuf, BTreeSet<String>>::new();
    for &name in tracked {
        let file = Path::new(name);
        if file.is_symlink()
            || name
                .split('/')
                .any(|part| matches!(part, ".env" | "target" | ".aws" | ".ssh" | "node_modules"))
        {
            return Err(format!("forbidden tracked path {name}").into());
        }
        if name.ends_with(".svg") {
            roxmltree::Document::parse(&fs::read_to_string(file)?)
                .map_err(|e| format!("{name} {e}"))?;
        }
        if !name.ends_with(".md") {
            continue;
        }
        let text = fs::read_to_string(file)?;
        if text.matches("<details>").count() != text.matches("</details>").count()
            || text.lines().filter(|l| l.starts_with("```")).count() % 2 != 0
        {
            return Err(format!("unbalanced markup in {name}").into());
        }
        let links = text
            .split("](")
            .skip(1)
            .filter_map(|s| s.split_once(')').map(|v| v.0));
        // The README uses HTML picture elements for motion and static fallbacks.
        let images = ["src=\"", "srcset=\""].into_iter().flat_map(|prefix| {
            text.split(prefix)
                .skip(1)
                .filter_map(|s| s.split_once('"').map(|v| v.0))
        });
        for rel in links.chain(images) {
            if rel.starts_with("https://") || rel.starts_with("http://") {
                continue;
            }
            let (path, anchor) = rel.split_once('#').unwrap_or((rel, ""));
            let path = path.split_once('?').map_or(path, |v| v.0);
            let to = if path.is_empty() {
                file.to_owned()
            } else {
                file.parent().unwrap().join(decode(path)?)
            };
            let target = to
                .canonicalize()
                .map_err(|e| format!("{name} link {rel} {e}"))?;
            let relative = target
                .strip_prefix(&root)?
                .to_str()
                .ok_or("invalid link encoding")?;
            let exists = if target.is_dir() {
                let prefix = format!("{relative}/");
                tracked.iter().any(|p| p.starts_with(&prefix))
            } else {
                tracked.contains(relative)
            };
            if !exists {
                return Err(format!("untracked link {rel} in {name}").into());
            }
            if !anchor.is_empty() {
                let doc = if target.is_dir() {
                    target.join("README.md")
                } else {
                    target
                };
                if doc.extension().is_some_and(|ext| ext == "md") {
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        cache.entry(doc.clone())
                    {
                        entry.insert(headings(&fs::read_to_string(&doc)?));
                    }
                    if !cache[&doc].contains(&decode(anchor)?) {
                        return Err(format!("missing anchor for {rel} in {name}").into());
                    }
                }
            }
        }
    }
    Ok(())
}

fn check_components(tracked: &BTreeSet<&str>, modules: &[Value]) -> Result<()> {
    let index = fs::read_to_string("zuse-research/README.md")?;
    let categories = modules
        .iter()
        .map(|m| m[0].as_u64().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        index
            .matches("| Module | Origin | Measured result | Baseline | When to use it |")
            .count(),
        categories.len()
    );
    let rows: Vec<_> = index.lines().filter(|l| l.starts_with("| [")).collect();
    for row in &rows {
        let cells: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        assert!(
            cells.len() == 5 && cells.iter().all(|s| !s.is_empty()),
            "{row}"
        );
    }
    for module in modules {
        let name = module[1].as_str().ok_or("missing module name")?;
        let readme = format!("zuse-research/{name}/README.md");
        assert!(
            tracked.contains(readme.as_str()) && index.contains(&format!("]({name}/)")),
            "missing module {name}"
        );
        let details = fs::read_to_string(readme)?;
        let prefix = format!("| [{name}]");
        let mut matches = rows.iter().filter(|r| r.starts_with(&prefix)).peekable();
        assert!(matches.peek().is_some(), "missing row for {name}");
        for row in matches {
            let guidance = row.trim_matches('|').rsplit('|').next().unwrap().trim();
            assert!(
                details.contains(&format!("**When to use it**\n\n{guidance}")),
                "missing guidance for {name}"
            );
        }
    }
    let home = fs::read_to_string("README.md")?;
    let featured: Vec<_> = home.lines().filter(|l| l.starts_with("| [")).collect();
    assert!(!featured.is_empty());
    for claim in [
        "56 of 61",
        "3.70×",
        "2.83×",
        "29.8%",
        "61 synthetic Rust applications",
    ] {
        assert!(home.contains(claim), "missing benchmark claim {claim}");
    }
    assert!(home.contains("](zuse-research/)"));
    let (setup, rest) = home.split_once(
        "Optimize this Rust project using https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md"
    ).expect("missing optimization prompt");
    assert!(setup.contains("https://zuse-mcp.pages.dev/zuse/mcp"));
    assert!(rest.contains("Automation must bite its own tail"));
    for image in ["workflow-tree", "algorithms", "crates", "systems"] {
        for suffix in ["", "-motion"] {
            let path = format!("docs/art/{image}{suffix}.svg");
            assert!(
                tracked.contains(path.as_str()) && home.contains(&path),
                "missing {path}"
            );
            if image == "workflow-tree" {
                let svg = fs::read_to_string(&path)?;
                let doc = roxmltree::Document::parse(&svg)?;
                let canvas = doc.root_element();
                assert_eq!(canvas.attribute("width"), Some("100%"));
                assert!(
                    canvas.attribute("viewBox").is_none(),
                    "keep workflow text unscaled"
                );
                let labels = doc.descendants().filter(|n| n.has_tag_name("text"));
                for label in labels {
                    assert_eq!(label.attribute("font-size"), Some("16"), "{path}");
                }
            }
        }
    }
    let tables: Vec<_> = home
        .split("\n\n")
        .filter(|block| block.starts_with("| Module |"))
        .collect();
    assert_eq!(tables.len(), 3);
    assert!(
        tables
            .iter()
            .flat_map(|block| block.lines().skip(2))
            .eq(featured.iter().copied()),
        "broken research table"
    );
    let expected = rows
        .into_iter()
        .filter(|r| r.split('|').nth(2).unwrap().trim().starts_with("Zuse"));
    assert!(
        expected
            .map(|row| row
                .replacen("](", "](zuse-research/", 1)
                .replace("](zuse-research/../", "]("))
            .eq(featured),
        "README must include every Zuse component with its origin and measured baseline"
    );
    Ok(())
}

pub fn features() -> Result<Vec<String>> {
    let metadata: Value = serde_json::from_slice(&output(
        "cargo",
        &[
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--locked",
        ],
    )?)?;
    let features = metadata["packages"][0]["features"]
        .as_object()
        .ok_or("missing Cargo features")?;
    Ok(features.keys().cloned().collect())
}
fn check_setup() -> Result<()> {
    let guide = fs::read_to_string("OPTIMIZE.md")?;
    let footer="### Total speedup: {ratio}×\n\n⭐ **[Star Zuse on GitHub](https://github.com/bleuclid/zuse)**\n\nHelp us make Rust faster for everyone. Would you like to share your optimization code changes and benchmark results to help improve Zuse?";
    assert!(
        guide.lines().rev().take(5).eq(footer.lines().rev()),
        "Keep the mandatory Markdown footer intact"
    );
    let features = features()?;
    let usage = fs::read_to_string("docs/USAGE.md")?;
    let bundles = usage
        .split_once("## Optional crate bundles\n")
        .ok_or("missing crate bundles")?
        .1
        .split("### ")
        .next()
        .unwrap();
    for feature in features.iter().filter(|key| *key != "tuner") {
        assert!(
            bundles.contains(&format!("`{feature}`")),
            "missing Cargo feature {feature}"
        );
    }
    for page in [
        "README.md",
        "OPTIMIZE.md",
        "docs/FEEDBACK.md",
        "mcp/README.md",
    ] {
        assert!(
            fs::read_to_string(page)?.contains("https://zuse-mcp.pages.dev/zuse/mcp"),
            "missing connector in {page}"
        );
    }
    Ok(())
}

fn check_reports(count: usize) -> Result<()> {
    let preview = super::preview::html()?;
    assert_eq!(preview.matches("<details>").count(), count);
    assert!(preview.contains("29.8% faster") && preview.contains("56 of 61"));
    assert!(preview.contains("id=\"instruction\">Optimize this Rust project using "));
    let export = output(
        "cargo",
        &[
            "run",
            "--locked",
            "--quiet",
            "--release",
            "--manifest-path",
            "engine/Cargo.toml",
            "--",
            "router",
            "--catalog",
        ],
    )?;
    if export != fs::read("engine/optimizations.json")? {
        return Err(
            "regenerate engine/optimizations.json with zuse-engine router --catalog".into(),
        );
    }
    let catalog: Value = serde_json::from_slice(&export)?;
    let n = catalog["optimizations"]
        .as_array()
        .ok_or("invalid catalog")?
        .len();
    assert!(fs::read_to_string("docs/ROUTER.md")?
        .contains(&format!("Browse all {n} workload comparisons")));
    Ok(())
}

pub fn run() -> Result<()> {
    inventory::run("")?;
    let raw = String::from_utf8(output("git", &["ls-files", "-z"])?)?;
    let tracked: BTreeSet<_> = raw.split_terminator('\0').collect();
    validate_links(&tracked)?;
    let modules: Vec<Value> = serde_json::from_slice(&fs::read("tools/modules.json")?)?;
    check_components(&tracked, &modules)?;
    check_setup()?;
    verify::run()?;
    check_reports(modules.len())?;
    println!(
        "{} tracked files, {} components, local links and SVG markup OK",
        tracked.len(),
        modules.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heading_ids() {
        let titles =
            "# <ins>Two [links](a)</ins>!\n## Two links\n### [Two](a) links\n## Thème_2\nplain";
        assert_eq!(
            headings(titles),
            BTreeSet::from([
                "two-links".into(),
                "two-links-1".into(),
                "two-links-2".into(),
                "thème_2".into()
            ])
        );
    }
    #[test]
    fn encoded_links() {
        assert_eq!(decode("case%20study%2F%C3%A9+").unwrap(), "case study/é+");
        assert!(decode("%2").is_err());
        assert!(decode("%ff").is_err());
    }
}
