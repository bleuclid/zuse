//! Restrict comparison sets by explicit lockfile or source scan.
use super::*;
pub(super) fn filter(args: &[String], lock: Option<&str>, query: &str, summary: bool) -> Result<V> {
    let mut rows = scan::filter(args)?;
    let names = if let Some(path) = lock {
        let lock: V = toml::from_str(&fs::read_to_string(path)?)?;
        let mut names = BTreeSet::new();
        for p in lock["package"].as_array().into_iter().flatten() {
            names.insert(p["name"].as_str().ok_or("missing package name")?.to_owned());
        }
        Some(names)
    } else {
        None
    };
    let q = query.to_lowercase();
    let values = rows.as_array_mut().ok_or("invalid catalog")?;
    values.retain(|r| {
        names.as_ref().is_none_or(|names| {
            r["crates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| names.contains(c.as_str().unwrap()))
        }) && (q.is_empty()
            || r.as_object()
                .unwrap()
                .iter()
                .filter(|(k, _)| *k != "source")
                .map(|(_, v)| v.as_str().map_or_else(|| v.to_string(), str::to_string))
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
                .contains(&q))
    });
    if summary {
        scan::summarize(values)
    } else {
        Ok(rows)
    }
}
