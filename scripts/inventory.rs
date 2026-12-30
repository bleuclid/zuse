//! Keep a single owner for every tracked file and preserve group order.
use super::*;
use std::process::Command;
pub fn run(mode: &str) -> Result<()> {
    let output = Command::new("git").args(["ls-files", "-z"]).output()?;
    if !output.status.success() {
        return Err("git ls-files failed".into());
    }
    let raw = String::from_utf8(output.stdout)?;
    let files: Vec<_> = raw.split_terminator('\0').collect();
    let groups: Vec<(String, Vec<(String, String)>)> =
        serde_json::from_str(&fs::read_to_string("scripts/inventory.json")?)?;
    let mut owners = BTreeMap::new();
    let mut text=format!("# Repository map\n\nAll {} tracked files are grouped by purpose. A folder includes its local tests, data and notices. Toolkit entries include optional features, standalone crates and upstream patches. See the [project guide](INDEX.md) for how each is used.\n\nRun `cargo run --manifest-path scripts/Cargo.toml -- inventory --json` for individual file paths. When adding a new area, update [the rules](../scripts/inventory.json), stage the new files and run `cargo run --manifest-path scripts/Cargo.toml -- inventory --write`.\n",files.len());
    for (category, topics) in &groups {
        text += &format!("\n## {category}\n\n| Purpose | Files | Locations |\n|---|---:|---|\n");
        for (topic, patterns) in topics {
            let mut links = vec![];
            let mut count = 0;
            for pattern in patterns.split_whitespace() {
                let before = count;
                let glob = glob::Pattern::new(&if pattern.ends_with('/') {
                    format!("{pattern}*")
                } else {
                    pattern.into()
                })?;
                for &path in &files {
                    if !pattern.ends_with('/')
                        && path.matches('/').count() != pattern.matches('/').count()
                    {
                        continue;
                    }
                    if !glob.matches(path) {
                        continue;
                    }
                    if owners.insert(path, (category, topic)).is_some() {
                        return Err(format!("duplicate ownership for {path}").into());
                    }
                    count += 1;
                }
                if before == count {
                    return Err(format!("empty rule {pattern}").into());
                }
                let target = pattern.split_once('*').map_or(pattern, |(parent, _)| {
                    &parent[..parent.rfind('/').map_or(0, |n| n + 1)]
                });
                links.push(format!("[`{pattern}`](../{target})"));
            }
            text += &format!("| {topic} | {count} | {} |\n", links.join(" · "));
        }
    }
    for path in &files {
        if !owners.contains_key(path) {
            return Err(format!("uncategorized {path}").into());
        }
    }
    match mode{
 "--json"=>println!("{}",serde_json::to_string(&owners.into_iter().map(|(path,(category,topic))|serde_json::json!({"path":path,"category":category,"topic":topic})).collect::<Vec<_>>())?),
 "--write"=>fs::write("docs/FILES.md",text)?,
 ""=>{if fs::read_to_string("docs/FILES.md")?!=text{return Err("stale inventory, run inventory --write".into())}
 println!("{} files assigned exactly once across {} categories",files.len(),groups.len())}
 _=>return Err("use inventory [--json|--write]".into())
 }
    Ok(())
}
