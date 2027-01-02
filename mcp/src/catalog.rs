//! Shared catalog semantics for the local stdio and hosted MCP transports.
use serde_json::Value as V;

pub const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

pub fn valid_term(term: &str) -> bool {
    !term.trim().is_empty()
        && term.encode_utf16().count() <= 96
        && !term.chars().any(|c| c.is_ascii_control())
}

pub fn search(rows: &V, tool: &str, key: &str) -> String {
    let q = key
        .trim()
        .to_lowercase()
        .split([' ', '_', '-'])
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let op = q.replace(' ', "-");
    let mut matches = vec![];
    if let Some(row) = rows.get(&op) {
        matches.push((op.as_str(), row))
    } else {
        for (name, row) in rows.as_object().unwrap() {
            if name.replace('-', " ").contains(&q)
                || std::iter::once(&row["title"])
                    .chain(row["aliases"].as_array().into_iter().flatten())
                    .any(|v| v.as_str().is_some_and(|s| s.to_lowercase().contains(&q)))
            {
                matches.push((name.as_str(), row))
            }
        }
    }
    match tool {
        "list_operations" => matches
            .iter()
            .map(|(n, r)| format!("{n} — {}", r["title"].as_str().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n"),
        "search_functions" => matches
            .iter()
            .take(3)
            .filter_map(|(_, r)| r["functions"].as_str().filter(|s| !s.is_empty()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ if matches.len() == 1 => matches[0].1[if tool == "get_benchmarks" {
            "benchmarks"
        } else {
            "alternatives"
        }]
        .as_str()
        .unwrap_or_default()
        .into(),
        _ => String::new(),
    }
}
