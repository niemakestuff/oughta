use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn other_rig_errors_say_why() {
    let dir = project(
        &spec(&[("x", "always"), ("z", "always"), ("y", "always")], ""),
        &[
            (
                "x",
                &rig("    ctx.create_context_for_rig(\"nope\")\n    return Verdict.Pass"),
            ),
            (
                "z",
                &rig("    ctx.create_context_for_rig(\"y\")\n    return Verdict.Pass"),
            ),
            ("y", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "z"]);
    let (_, v) = json(p, &["run"]);
    let x = row(&v, "x");
    assert_eq!(x["verdict"], "ERROR");
    assert!(
        x["reason"]
            .as_str()
            .unwrap()
            .contains("`nope` is not a concrete ought in the spec"),
        "{x}"
    );
    let z = row(&v, "z");
    assert_eq!(z["verdict"], "ERROR");
    assert!(
        z["reason"].as_str().unwrap().contains(
            "`y` has drift MISSING, so its rig can't be used: only oughts with drift OK can"
        ),
        "{z}"
    );
}
