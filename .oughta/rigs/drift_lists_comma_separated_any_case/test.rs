use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;
use serde_json::Value;

#[test]
fn drift_lists_comma_separated_any_case() {
    let dir = project(
        &spec(&[("x", "always"), ("y", "always")], ""),
        &[("x", PASSING_RIG), ("y", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["x"]);
    let concrete = |v: &Value| -> Vec<String> {
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "concrete")
            .map(|e| e["name"].as_str().unwrap().to_string())
            .collect()
    };
    let (code, v) = json(p, &["status", "--drift", "missing,Ok"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(concrete(&v), ["x", "y"]);
    let (_, v) = json(p, &["status", "--drift", "Missing"]);
    assert_eq!(concrete(&v), ["y"]);
    let (_, v) = json(p, &["run", "--skip-cue", "--drift", "stale,missing"]);
    assert_eq!(row(&v, "y")["result"], "read", "{v}");
    let (_, v) = json(p, &["drill", "--drift", "Stale,MISSING"]);
    assert_eq!(row(&v, "y")["result"], "read", "{v}");
    for args in [
        &["status", "--drift", "nope"][..],
        &["run", "--drift", "MISSING,nope"][..],
        &["drill", "--drift", "sometimes"][..],
    ] {
        assert_eq!(go(p, args).code, 2, "{args:?}");
    }
}
