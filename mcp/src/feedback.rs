//! Ingest only. The caller handles HTTP, consent headers, rate limits and
//! conditional storage. This module has no network or filesystem access.
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "../../engine/src/feedback_schema.rs"]
mod schema;
#[path = "../../engine/src/strict.rs"]
mod strict;

pub const MAX_BYTES: usize = schema::LIMIT;
const CONNECTOR_LIMIT: usize = 12_288;

fn matches_digest(bytes: &[u8], digest: &str) -> bool {
    digest.len() == 64 && format!("{:x}", Sha256::digest(bytes)) == digest
}

/// Check the exact preview bytes against the receipt, then emit the validated object.
/// Never use input text, object keys or error details in the response.
pub fn validate(raw: &[u8], digest: &str) -> Result<Vec<u8>, u16> {
    if raw.len() > MAX_BYTES {
        return Err(413);
    }
    if !matches_digest(raw, digest) {
        return Err(400);
    }
    let data = strict::parse(raw).map_err(|_| 400u16)?;
    schema::validate(&data).map_err(|_| 422u16)?;
    serde_json::to_vec(&data).map_err(|_| 503)
}

/// The connector transports compact JSON. Restore the approved pretty preview
/// (including its trailing newline) in original field order for the receipt.
pub fn connector(args: &Value) -> Option<Vec<u8>> {
    if args.as_object()?.len() != 3 || args["consent"] != "reviewed-v1" {
        return None;
    }
    let digest = args["sha256"].as_str()?;
    let preview = args["preview"].as_str()?.as_bytes();
    if preview.len() > CONNECTOR_LIMIT {
        return None;
    }
    let data = strict::parse(preview).ok()?;
    schema::validate(&data).ok()?;
    if serde_json::to_vec(&data).ok()? != preview {
        return None;
    }
    let mut body = serde_json::to_vec_pretty(&data).ok()?;
    body.push(b'\n');
    matches_digest(&body, digest).then_some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn payload() -> Value {
        json!({
            "schema":1, "architecture":"unknown", "technique":"repeat",
            "rationale":"Reuse a count", "final_passed":true, "final_ns":[[100,80]],
            "changes":[{"before":["count()"],"after":["n"]}],
            "trials":[{"id":"c1-e1","decision":"champion","tests_passed":true,
                "training_ns":[[100,80]],"validation_ns":[[90,70]],"changes":[],
                "original_training_ns":[],"original_validation_ns":[],
                "notes":{"method":"count once","hypothesis":"reduce work","outcome":"won both comparisons"}
            }], "resources":{"peak_bytes":[103,91]}
        })
    }
    fn digest(raw: &[u8]) -> String {
        format!("{:x}", Sha256::digest(raw))
    }
    fn args(p: &Value) -> Value {
        let body = format!("{p:#}\n");
        json!({"consent":"reviewed-v1","sha256":digest(body.as_bytes()),"preview":p.to_string()})
    }

    #[test]
    fn connector_restores_exact_preview_and_accepts_identical_retries() {
        let p = payload();
        let args = args(&p);
        // Receipt from the previous JavaScript connector's synthetic fixture.
        assert_eq!(
            args["sha256"],
            "c108103a0e1034b97f6251924c43545f74cce193c0489088d862e8e8c606139a"
        );
        for _ in 0..2 {
            let raw = connector(&args).unwrap();
            assert_eq!(raw, format!("{p:#}\n").as_bytes());
            assert_eq!(
                validate(&raw, args["sha256"].as_str().unwrap()).unwrap(),
                p.to_string().as_bytes()
            );
        }
    }

    #[test]
    fn connector_rejects_changed_approval_or_unreviewed_data() {
        let p = payload();
        let mut changed = p.clone();
        changed["technique"] = json!("different");
        for (key, value) in [
            ("consent", Value::Null),
            ("consent", json!("")),
            ("raw", json!("file")),
            ("preview", json!("{")),
            ("preview", json!("x".repeat(12289))),
            ("sha256", json!("1".repeat(64))),
            ("preview", json!(changed.to_string())),
            ("preview", json!(format!(" {p}"))),
        ] {
            let mut input = args(&p);
            input[key] = value;
            assert!(connector(&input).is_none());
        }
        let mut large = p;
        large["changes"][0]["before"] = json!(vec!["é".repeat(500); 13]);
        assert!(connector(&args(&large)).is_none());
    }

    #[test]
    fn strict_transport() {
        for raw in [b"{".as_slice(), b"\xff", br#"{"schema":1,"schema":1}"#] {
            assert_eq!(validate(raw, &digest(raw)), Err(400));
        }
        let compact = payload().to_string();
        let raw = compact.as_bytes();
        assert_eq!(validate(raw, "changed"), Err(400));
        assert_eq!(validate(raw, &digest(raw)).unwrap(), raw);
        assert_eq!(validate(&vec![0; MAX_BYTES + 1], ""), Err(413));
    }

    #[test]
    fn reject_secrets_and_invalid_nested_fields_through_both_routes() {
        let p = payload();
        let mut extra = p.clone();
        extra["raw"] = json!("full checklist");
        let mut invalid = vec![extra];
        for (path, value) in [
            ("/technique", json!("password")),
            ("/changes/0/before/0", json!("private@example.org")),
            ("/trials/0/notes/method", json!("/home/person/file.rs")),
            ("/trials/0/notes/hypothesis", json!("Bearer abc")),
            ("/trials/0/id", json!("c0-e1")),
            ("/trials/0/decision", json!("pending")),
            ("/trials/0/training_ns", json!([[0, 10]])),
            ("/trials/0/changes", json!([{"before":[],"after":[]}])),
            ("/resources", json!({"peak_bytes":[1,9007199254740992_u64]})),
            ("/final_ns", json!([])),
            ("/trials", json!([p["trials"][0], p["trials"][0]])),
        ] {
            let mut bad = p.clone();
            *bad.pointer_mut(path).unwrap() = value;
            invalid.push(bad);
        }
        for bad in invalid {
            let raw = serde_json::to_vec(&bad).unwrap();
            assert_eq!(validate(&raw, &digest(&raw)), Err(422));
            assert!(connector(&args(&bad)).is_none());
        }
    }
}
