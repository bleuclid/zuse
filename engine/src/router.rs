//! Local Crate Map queries and reproducible catalog export.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "evidence.rs"]
mod evidence;
#[path = "project_hints.rs"]
mod project_hints;
#[path = "recipes.rs"]
mod recipes;
#[path = "report.rs"]
mod report;
#[path = "research_candidates.rs"]
pub mod research_candidates;
#[cfg(test)]
#[path = "test_router.rs"]
mod tests;
const HEADER: &str = r###"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Zuse · Crate Map</title>
<style>
body{margin:5% auto;padding:0 5%;max-width:1150px;background:#101112;color:#eee;font:16px/1.5 system-ui}
header,small{font:14px monospace;letter-spacing:.12em;color:#bbb}
header{padding:12px 0;border-bottom:1px solid #555}
main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,310px),1fr));gap:16px}
article{background:#1c1d1f;padding:20px;border-top:2px solid #aaa}
h1{font-size:clamp(36px,6vw,74px);letter-spacing:-.05em;margin:.35em 0}
h2{font-size:19px;margin:10px 0} p{color:#ccc} a{color:white}
input{font:inherit;padding:12px;width:100%;box-sizing:border-box}
output{display:block;margin:16px 0;color:#ccc} [hidden]{display:none}
</style><header>█▓▒░ ZUSE / RUST PERFORMANCE RESEARCH</header>
<h1>Crate Map</h1><p>Find a workload, then test the suggested option against your own code.
Results apply to the linked comparisons only.</p>
<input type="search" aria-label="Search comparisons" placeholder="Search workloads or crates">
<output aria-live="polite"></output><main>"###;
const FOOTER: &str = r###"</main><script>
const input=document.querySelector('input');
function filter(){
 let count=0;
 for(const card of document.querySelectorAll('article')){
  card.hidden=!card.textContent.toLowerCase().includes(input.value.trim().toLowerCase());
  if(!card.hidden)count++;
 }
 document.querySelector('output').textContent=count+' comparisons';
}
input.oninput=filter;filter();
</script></html>"###;

fn bundle(r: &V) -> V {
    let result = match (
        r["operation"].as_str().unwrap(),
        r["method"].as_str().unwrap(),
    ) {
        ("byte-sort" | "utf8" | "integer-format" | "multi-search", "zuse-feature") => "phase3",
        ("glob", "std") => "zglob",
        ("glob", "dependency") => "zglob-set",
        ("jpeg", _) => "zimage",
        ("literal-search" | "multi-search" | "integer-format", _) => "ztext",
        ("line-reading" | "fragmented-reads", _) => "zio",
        ("pagination", _) if r["area"] == "algorithms" => "zsort",
        ("record-reuse", "zuse-feature") | ("buffer-reuse", _) => "zsystem",
        ("percentiles", _) => "zstats",
        ("typed-json", "zuse-feature") => "zjson-parse",
        ("json-paths", "zuse-feature") => "zjson",
        ("key-counts", "std") => "zmap",
        ("utf8", "dependency") => "zutf8",
        ("base64-encode" | "base64-decode", _) => "zbase64",
        ("lz4", _) => "zlz4",
        _ => return V::Null,
    };
    json!(result)
}
fn source(path: &str) -> Result<String> {
    let (page, anchor) = path.split_at(path.find('#').unwrap_or(path.len()));
    let mut parts = vec!["docs"];
    for piece in page.split('/') {
        match piece {
            "" | "." => (),
            ".." => {
                parts.pop().ok_or("outside repository")?;
            }
            p => parts.push(p),
        }
    }
    if page.ends_with('/') {
        parts.push("README.md")
    }
    Ok(format!(
        "https://github.com/bleuclid/zuse/blob/main/{}{anchor}",
        parts.join("/")
    ))
}
// Stable field order is part of the public generated artifact.
struct Ordered<'a>(&'a V);
impl serde::Serialize for Ordered<'_> {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::{SerializeMap, SerializeSeq};
        match self.0 {
            V::Array(a) => {
                let mut seq = serializer.serialize_seq(Some(a.len()))?;
                for v in a {
                    seq.serialize_element(&Ordered(v))?;
                }
                seq.end()
            }
            V::Object(o) => {
                let order = if o.contains_key("candidate") {
                    "workload candidate runtime feature action controls passed runs range"
                } else {
                    "parser_action profiles workload crates try_first origin baseline evidence check source bundle area method operation signals change verify"
                };
                let mut entries: Vec<_> = o.iter().collect();
                entries.sort_by_key(|(k, _)| {
                    order
                        .split_whitespace()
                        .position(|s| s == k.as_str())
                        .unwrap_or(usize::MAX)
                });
                let mut obj = serializer.serialize_map(Some(entries.len()))?;
                for (k, v) in entries {
                    obj.serialize_entry(k, &Ordered(v))?;
                }
                obj.end()
            }
            v => v.serialize(serializer),
        }
    }
}
fn catalog() -> Result<String> {
    let mut recipes = recipes::recipes();
    let profiles = evidence::profiles()?;
    let mut rows = vec![];
    for line in include_str!("../../docs/ROUTER.md")
        .lines()
        .filter(|l| l.starts_with("| ["))
    {
        let [link, crates, first, origin, base, result, check]: [&str; 7] = line
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "invalid Crate Map row")?;
        let (name, path) = link
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|s| s.split_once("]("))
            .ok_or("invalid comparison link")?;
        let mut row = recipes
            .remove(name)
            .ok_or_else(|| format!("missing or duplicate recipe {name}"))?;
        row["bundle"] = bundle(&row);
        if row["bundle"] == "zjson-parse" {
            row["parser_action"] = json!(checklist::parser_action())
        }
        for (k, v) in profiles.as_object().unwrap() {
            if v["workload"] == name {
                row["profiles"][k] = v.clone();
            }
        }
        for (k, v) in [
            ("workload", name),
            ("try_first", first),
            ("origin", origin),
            ("baseline", base),
            ("evidence", result),
            ("check", check),
        ] {
            row[k] = json!(v)
        }
        row["source"] = json!(source(path)?);
        row["crates"] = if crates == "—" {
            json!([])
        } else {
            json!(crates.split(", ").collect::<Vec<_>>())
        };
        rows.push(row);
    }
    if !recipes.is_empty() {
        return Err("unmatched recipes".into());
    }
    let body = serde_json::to_string_pretty(&Ordered(&V::Array(rows)))?;
    Ok(format!(
        "{}{}\n}}\n",
        recipes::HEADER,
        body[1..].replace('\n', "\n  ")
    ))
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
fn strings(v: &V) -> String {
    v.as_array()
        .unwrap()
        .iter()
        .filter_map(V::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}
fn choice(plan: &V) -> String {
    if plan["action"] == "benchmark_candidate" {
        plan["runtime"].as_str().unwrap().into()
    } else {
        strings(&plan["controls"])
    }
}
fn html(rows: &[V]) -> String {
    use std::fmt::Write;
    let mut out = format!("{HEADER}\n");
    for row in rows {
        let (category, name) = row["workload"].as_str().unwrap().split_once(" · ").unwrap();
        let f = |key: &str| esc(row[key].as_str().unwrap());
        let mut detail = String::new();
        if let Some(profiles) = row["profiles"].as_object() {
            detail.push_str("<details><summary>Compare input profiles</summary><ul>");
            for (key, plan) in profiles {
                write!(
                    detail,
                    "<li>{} → {} ({}/6 candidate passes)</li>",
                    esc(key),
                    esc(&choice(plan)),
                    plan["passed"]
                )
                .unwrap();
            }
            detail.push_str("</ul></details>");
        }
        writeln!(
            out,
            r#"<article><small>{}</small>
<h2>{}</h2>Try <strong>{}</strong>
<p>{} · Baseline — {}</p><p>{}</p><p>{}</p>
<p>{}</p>{detail}<a href="{}">View evidence ↗</a></article>"#,
            esc(&category.to_uppercase()),
            esc(name),
            f("try_first"),
            f("origin"),
            f("baseline"),
            f("evidence"),
            f("check"),
            esc(&strings(&row["crates"])),
            f("source")
        )
        .unwrap();
    }
    format!("{out}{FOOTER}\n")
}
fn text(rows: &[V], summary: bool) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    if summary {
        if rows.is_empty() {
            return "No matching operations. Try removing filters.\n".into();
        }
        writeln!(
            out,
            "{} operations · {} comparisons · verify with a profiler",
            rows.len(),
            rows.iter()
                .map(|r| r["comparisons"].as_u64().unwrap())
                .sum::<u64>()
        )
        .unwrap();
    } else if rows.is_empty() {
        return "No comparisons matched. Try a workload search without --lock.\n".into();
    }
    for r in rows {
        let field = |k: &str| r[k].as_str().unwrap();
        let loc = &r["locations"][0];
        let hint = loc["file"].as_str().map(|p| format!("{p}:{}", loc["line"]));
        if summary {
            let h = hint.unwrap_or_else(|| {
                r["locked_versions"]
                    .as_object()
                    .filter(|o| !o.is_empty())
                    .map_or("catalog".into(), |o| {
                        o.keys().cloned().collect::<Vec<_>>().join(", ")
                    })
            });
            writeln!(
                out,
                "{:<24} {:>2}  {h}",
                field("operation"),
                r["comparisons"].as_u64().unwrap()
            )
            .unwrap();
            continue;
        }
        if let Some(p) = r["profiles"].as_object() {
            let choices = p
                .iter()
                .filter(|(_, v)| v["action"] == "benchmark_candidate")
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                out,
                "{} → benchmark for {choices}",
                p.values().next().unwrap()["runtime"].as_str().unwrap()
            )
            .unwrap();
        }
        if let Some(a) = r["parser_action"].as_str() {
            writeln!(out, "zjson-parse {a}").unwrap();
        }
        if let Some(h) = hint {
            writeln!(out, "{h} ({})", loc["signal"].as_str().unwrap()).unwrap();
        }
        writeln!(
            out,
            "{} → test {} ({})\n  Baseline — {}\n  {}\n  {}\n  {}\n  {}\n  {}",
            field("workload"),
            field("try_first"),
            field("origin"),
            field("baseline"),
            field("evidence"),
            field("change"),
            field("check"),
            field("verify"),
            field("source")
        )
        .unwrap();
    }
    if summary {
        out.push_str("Replace --summary with --operation ID to see controls and checks.\n");
    }
    out
}
pub fn run(args: &[String]) -> Result<V> {
    if args == ["--help"] || args == ["-h"] {
        return Ok(V::String("zuse-engine router [--project DIR | --lock PATH] [--query TEXT] [--area NAME] [--bundle FEATURE] [--operation ID] [--summary] [--html | --json]\n  --catalog                             rebuild the full catalog on stdout\n  --profiles | --route PROFILE          list or choose measured input profiles\n  --checklist --project DIR             generate a complete scan template\n  --validate-checklist FILE [--project DIR]  validate and optionally rescan\n".into()));
    }
    let mut opts = BTreeMap::new();
    let mut scan_args = vec![];
    let mut iter = args.iter();
    while let Some(k) = iter.next() {
        let v = match k.as_str() {
            "--query"
            | "--operation"
            | "--bundle"
            | "--area"
            | "--project"
            | "--lock"
            | "--validate-checklist"
            | "--route" => iter.next().ok_or("missing value")?.as_str(),
            "--summary" | "--json" | "--html" | "--profiles" | "--catalog" | "--checklist" => "",
            _ => return Err(format!("unknown option {k}").into()),
        };
        if opts.insert(k.as_str(), v).is_some() {
            return Err(format!("duplicate option {k}").into());
        }
        if matches!(
            k.as_str(),
            "--operation" | "--bundle" | "--area" | "--project"
        ) {
            scan_args.extend([k.clone(), v.to_owned()]);
        }
    }
    let get = |k: &str| opts.get(k).copied();
    let has = |k: &str| opts.contains_key(k);
    let only = |allowed: &[&str]| opts.keys().all(|k| allowed.contains(k));
    let (summary, as_json, as_html) = (has("--summary"), has("--json"), has("--html"));
    if (has("--lock") && has("--project")) || (as_html && (summary || as_json)) {
        return Err("incompatible filters".into());
    }
    if has("--catalog") {
        if opts.len() != 1 {
            return Err("catalog cannot be filtered".into());
        }
        return Ok(V::String(catalog()?));
    }
    if has("--checklist") || has("--validate-checklist") {
        if !only(&["--checklist", "--validate-checklist", "--project", "--json"])
            || has("--checklist") == has("--validate-checklist")
        {
            return Err("checklists require an unfiltered scan".into());
        }
        return report::process(get("--project"), get("--validate-checklist"));
    }
    if has("--route") || has("--profiles") {
        if !only(&["--route", "--profiles", "--json"]) || has("--route") == has("--profiles") {
            return Err("use route or profiles alone".into());
        }
        let routes = scan::profiles(get("--route"))?;
        if as_json {
            return Ok(routes);
        }
        let mut out = String::new();
        for (k, v) in routes.as_object().unwrap() {
            if v["action"] == "keep_original" {
                out += &format!("{k} → keep original (unknown profile)\n");
                continue;
            }
            out += &format!(
                "{k} → test {} first ({}/{} candidate passes)\n",
                choice(v),
                v["passed"],
                v["runs"]
            );
            if has("--route") {
                out+=&format!("Controls: {}\nConfirm equivalent output and local performance on independent batches before switching.\n",strings(&v["controls"]));
            }
        }
        return Ok(V::String(out));
    }
    if let Some(area) = get("--area") {
        if !matches!(area, "build" | "algorithms" | "crates" | "systems") {
            return Err("invalid workload area".into());
        }
    }
    if let Some(bundle) = get("--bundle") {
        let catalog: V = serde_json::from_str(include_str!("../optimizations.json"))?;
        if catalog["bundles"].get(bundle).is_none() {
            return Err("invalid bundle".into());
        }
    }
    let rows = project_hints::filter(
        &scan_args,
        get("--lock"),
        get("--query").unwrap_or(""),
        summary,
    )?;
    let list = rows.as_array().unwrap();
    Ok(if as_json {
        rows
    } else if as_html {
        V::String(html(list))
    } else {
        V::String(text(list, summary))
    })
}
