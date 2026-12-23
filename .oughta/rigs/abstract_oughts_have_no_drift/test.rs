use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, oughta, status_json, write};
use serde_json::Value;

#[test]
fn abstract_oughts_have_no_drift() {
    let dir = locked_project();
    let p = dir.path();
    let s = status_json(p);
    assert_eq!(s["top"]["kind"], "abstract");
    assert!(s["top"].get("drift").is_none(), "{}", s["top"]);
    assert_eq!(s["top"]["verdict"], "UNKNOWN", "{}", s["top"]);
    assert_eq!(s["one"]["drift"], "OK");
    // Even a folder named after it is no rig: the abstract ought stays without drift, and the
    // folder is an orphan (E0206).
    write(p, ".oughta/rigs/top/rig.star", PASSING_RIG);
    let s = status_json(p);
    assert!(s["top"].get("drift").is_none(), "{}", s["top"]);
    assert_eq!(s["top"]["verdict"], "UNKNOWN", "{}", s["top"]);
    assert_eq!(s["<orphans>"], serde_json::json!(["top"]));
    let filtered = oughta(p)
        .args(["status", "--drift", "OK", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&filtered.stdout).unwrap();
    for e in v["oughts"].as_array().unwrap() {
        assert_eq!(e["kind"] == "abstract", e.get("drift").is_none(), "{e}");
        if e["name"] == "top" {
            assert_eq!(e["verdict"], "UNKNOWN", "{e}");
        }
    }
}
