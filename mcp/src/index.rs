use super::server::Storage;
use serde_json::Value;
use std::{io::Read, sync::LazyLock};
type Page = (String, u64, u64, u64);
static PAGES: LazyLock<Vec<Page>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../pages.json")).unwrap());

async fn read(
    store: &impl Storage,
    kind: &str,
    file: u64,
    offset: u64,
    length: u64,
) -> Result<String, ()> {
    let bytes = store
        .read(&format!("v1/{kind}/{file}"), offset, length)
        .await?;
    let mut text = String::new();
    flate2::read::GzDecoder::new(&bytes[..])
        .read_to_string(&mut text)
        .map_err(|_| ())?;
    Ok(text)
}
fn string(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn label(v: &Value) -> String {
    v.as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string())
}
pub(super) async fn search(store: &impl Storage, name: &str, arg: &Value) -> Result<String, ()> {
    let prefix = name == "search_crates";
    let query = string(&arg[if prefix { "query" } else { "crate" }]).to_ascii_lowercase();
    let first = PAGES.partition_point(|p| p.0 <= query).saturating_sub(1);
    let mut matches = Vec::new();
    for (i, (key, file, offset, len)) in PAGES[first..].iter().take(2).enumerate() {
        if i > 0 && (!prefix || matches.len() >= 10 || !key.starts_with(&query)) {
            break;
        }
        let raw = read(store, "pages", *file, *offset, *len).await?;
        let rows: Vec<Value> = serde_json::from_str(&raw).map_err(|_| ())?;
        matches.extend(rows.into_iter().filter(|row| {
            let k = string(&row[0]).to_ascii_lowercase();
            if prefix {
                k.starts_with(&query)
            } else {
                k == query
            }
        }));
    }
    if matches.is_empty() {
        return Ok("No indexed match.".into());
    }
    let license = |row: &Value| {
        let s = string(&row[4]);
        format!(
            "{}{}",
            if s.is_empty() { "unknown" } else { s },
            if row[5] == true || row[5] == 1 {
                " | yanked"
            } else {
                ""
            }
        )
    };
    if prefix {
        return Ok(matches
            .iter()
            .take(10)
            .map(|row| {
                let desc = string(&row[3]);
                format!(
                    "{} {} | {} dependents | {}\n  {}",
                    string(&row[0]),
                    string(&row[1]),
                    label(&row[2]),
                    license(row),
                    if desc.is_empty() {
                        "No description".into()
                    } else {
                        desc.split_whitespace().collect::<Vec<_>>().join(" ")
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let row = matches
        .iter()
        .find(|r| r[0] == arg["crate"])
        .unwrap_or(&matches[0]);
    let version = string(&row[6]);
    let head = format!(
        "{}@{} | {} | {} indexed symbols",
        string(&row[0]),
        if version.is_empty() {
            string(&row[1])
        } else {
            version
        },
        license(row),
        label(&row[7])
    );
    if row[7].as_u64().unwrap_or(0) == 0 {
        return Ok(head);
    }
    let raw = read(
        store,
        "symbols",
        row[8].as_u64().ok_or(())?,
        row[9].as_u64().ok_or(())?,
        row[10].as_u64().ok_or(())?,
    )
    .await?;
    let term = string(&arg["query"]).to_ascii_lowercase();
    let mut groups: [Vec<String>; 4] = Default::default();
    for line in raw.lines() {
        let mut parts = line.split('\t');
        let (Some(kind), Some(path), Some(file), Some(num), Some(vis)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            continue;
        };
        if !path.to_ascii_lowercase().contains(&term) {
            continue;
        }
        let rank = 2 * usize::from(
            path.rsplit("::")
                .next()
                .unwrap_or("")
                .eq_ignore_ascii_case(&term),
        ) + usize::from(vis == "1");
        if groups[rank].len() < 12 {
            groups[rank].push(format!(
                "{kind} {path} {file}:{num}{}",
                if vis == "1" { "" } else { " [non-public]" }
            ))
        }
    }
    let lines = groups
        .into_iter()
        .rev()
        .flatten()
        .take(12)
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!(
        "{head}\n{}",
        if lines.is_empty() {
            "No matching symbols."
        } else {
            &lines
        }
    ))
}
