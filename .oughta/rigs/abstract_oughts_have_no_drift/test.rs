use crate::common;
use crate::helpers::drift_states::*;
use common::{oughta, status_json};
use serde_json::Value;

#[test]
fn abstract_oughts_have_no_drift() {
    let dir = locked_project();
    let p = dir.path();
    let s = status_json(p);
    assert_eq!(s["top"]["kind"], "abstract");
    assert!(s["top"].get("drift").is_none(), "{}", s["top"]);
    assert_eq!(s["one"]["drift"], "OK");
    // Even a folder named after it is no rig: the abstract ought stays without drift.
    let filtered = oughta(p)
        .args(["status", "--drift", "OK", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&filtered.stdout).unwrap();
    for e in v["oughts"].as_array().unwrap() {
        assert_eq!(e["kind"] == "abstract", e.get("drift").is_none(), "{e}");
    }
}
