use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::write;

#[test]
fn status_depth_zero_without_targets() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, out, err) = run(p, &["status", "--depth", "0"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "nothing to show\n");
    let (code, out, err) = run(p, &["status", "--depth", "0", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v, serde_json::json!({ "oughts": [], "orphans": [] }));
    write(p, ".oughta/rigs/stray/notes.txt", "x\n");
    let (code, out, err) = run(p, &["status", "--depth", "0"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.trim_end(),
        "! ORPHAN   stray  not a concrete ought in the spec"
    );
    let (_, out, _) = run(p, &["status", "--depth", "0", "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v, serde_json::json!({ "oughts": [], "orphans": ["stray"] }));
}
