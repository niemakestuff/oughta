use crate::common;
use crate::helpers::drift::*;
use common::{PASSING_RIG, drift_of, lock, status_json, write};

#[test]
fn missing_then_ok_after_lock() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        SPEC.replace("checked: always\ntwo", "checked: hourly\ntwo")
            .as_str(),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert_eq!(s["one"]["rig_exists"], false);
    assert_eq!(s["one"]["needs"], serde_json::json!(["cue", "probe"]));
    assert_eq!(s["two"]["needs"], serde_json::json!(["probe"]));
    write(p, ".oughta/rigs/two/rig.star", PASSING_RIG);
    // A rig alone is no lock entry.
    let s = status_json(p);
    assert_eq!(s["two"]["drift"], "MISSING");
    assert_eq!(s["two"]["rig_exists"], true);
    assert_eq!(s["two"]["needs"], serde_json::json!(["probe"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "one has no rig yet: {out}");
    assert!(out.contains("not locked: one — no rig yet"), "{out}");
    assert!(
        out.contains("Added:") && out.contains("two: Second thing. (checked: always)"),
        "{out}"
    );
    assert_eq!(drift_of(p, "two"), "OK");
    assert_eq!(drift_of(p, "one"), "MISSING");
}
