//! Shared by the local preview builder and the Cloudflare endpoint.
//! No unknown fields can be stored, even in a nested trial or code change.
use regex::Regex;
use serde_json::{json, Value as V};
use std::{collections::BTreeSet, sync::LazyLock};

pub(super) const LIMIT: usize = 262_144;
pub(super) const CONNECTOR_LIMIT: usize = 12_288;
pub(super) static ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^c[1-9][0-9]{0,3}-e[1-9][0-9]{0,3}$").unwrap());
static SENSITIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?-u:\b)(password|passwd|secret|api[_-]?key|access[_-]?token|authorization|bearer)(?-u:\b)|PRIVATE KEY|github_pat_|gh[pousr]_|AKIA[A-Z0-9]{16}|sk-[\w-]{12}|[\w.+-]+@[\w.-]+\.|/(Users|home|private|var|tmp|etc)/|[a-z]:\\|://|[\x00-\x08\x0a-\x1f\x7f]").unwrap()
});

fn require(ok: bool, msg: &'static str) -> Result<(), &'static str> {
    ok.then_some(()).ok_or(msg)
}
fn fields(v: &V, keys: &str) -> bool {
    v.as_object().is_some_and(|m| {
        m.len() == keys.split_whitespace().count()
            && keys.split_whitespace().all(|k| m.contains_key(k))
    })
}
fn safe(v: &V, limit: usize) -> bool {
    v.as_str().is_some_and(|s| {
        s.encode_utf16().count() <= limit
            && !SENSITIVE.is_match(s)
            && (limit == 1024 || !s.trim().is_empty())
    })
}
fn pair(v: &V) -> bool {
    v.as_array().is_some_and(|a| {
        a.len() == 2
            && a.iter()
                .all(|x| x.as_u64().is_some_and(|n| n > 0 && n < (1 << 53)))
    })
}
fn pairs(v: &V) -> bool {
    v.as_array()
        .is_some_and(|a| a.len() <= 200 && a.iter().all(pair))
}
fn code(v: &V) -> bool {
    v.as_array().is_some_and(|a| {
        a.len() <= 128
            && a.iter().all(|edit| {
                fields(edit, "before after")
                    && ["before", "after"].iter().all(|k| {
                        edit[*k].as_array().is_some_and(|lines| {
                            lines.len() <= 256 && lines.iter().all(|l| safe(l, 1024))
                        })
                    })
                    && (edit["before"] != json!([]) || edit["after"] != json!([]))
            })
    })
}
pub(super) fn validate(p: &V) -> Result<(), &'static str> {
    require(fields(p,"schema architecture technique rationale final_passed final_ns changes trials resources")&&p["schema"]==1,"expected only feedback preview fields")?;
    require(
        matches!(
            p["architecture"].as_str(),
            Some("arm64" | "x86_64" | "wasm32" | "other" | "unknown")
        ) && safe(&p["technique"], 96)
            && safe(&p["rationale"], 300),
        "invalid or sensitive summary",
    )?;
    require(
        (p["final_passed"].is_boolean() || p["final_passed"].is_null())
            && pairs(&p["final_ns"])
            && (p["final_passed"] != true || p["final_ns"] != json!([]))
            && code(&p["changes"]),
        "invalid final results or sensitive edits",
    )?;
    require(
        p["resources"].as_object().is_some_and(|m| {
            m.iter().all(|(k, v)| {
                matches!(k.as_str(), "peak_bytes" | "build_ns" | "binary_bytes") && pair(v)
            })
        }),
        "invalid resources",
    )?;
    let trials = p["trials"].as_array().ok_or("missing trials")?;
    require(
        trials.len() <= 100 && (!trials.is_empty() || p["final_ns"] != json!([])),
        "invalid trial count",
    )?;
    let mut seen = BTreeSet::new();
    for t in trials {
        require(fields(t,"id decision tests_passed training_ns validation_ns original_training_ns original_validation_ns changes notes"),"invalid trial fields")?;
        let id = t["id"].as_str().ok_or("missing trial ID")?;
        require(ID.is_match(id) && seen.insert(id), "invalid or repeated ID")?;
        require(
            matches!(
                t["decision"].as_str(),
                Some(
                    "champion"
                        | "qualified"
                        | "rejected"
                        | "blocked"
                        | "failed"
                        | "duplicate"
                        | "unchanged"
                        | "kept"
                        | "control"
                        | "deferred"
                        | "inapplicable"
                )
            ) && (t["tests_passed"].is_boolean() || t["tests_passed"].is_null()),
            "invalid decision",
        )?;
        require(
            fields(&t["notes"], "method hypothesis outcome")
                && ["method", "hypothesis", "outcome"]
                    .iter()
                    .all(|k| safe(&t["notes"][*k], 300)),
            "invalid or sensitive trial notes",
        )?;
        require(
            [
                "training_ns",
                "validation_ns",
                "original_training_ns",
                "original_validation_ns",
            ]
            .iter()
            .all(|k| pairs(&t[*k]))
                && code(&t["changes"]),
            "invalid measurements or sensitive code",
        )?;
    }
    Ok(())
}
