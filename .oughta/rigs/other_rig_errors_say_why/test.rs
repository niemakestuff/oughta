use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn other_rig_errors_say_why() {
    let dir = project(
        &spec(
            &[
                ("x", "always"),
                ("z", "always"),
                ("y", "always"),
                ("v", "always"),
                ("w", "always"),
            ],
            "",
        ),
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
            (
                "v",
                &rig("    ctx.create_context_for_rig(\"w\")\n    return Verdict.Pass"),
            ),
            ("w", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "z", "v", "w"]);
    let w = p.join(".oughta/rigs/w/rig.star");
    let edited = std::fs::read_to_string(&w).unwrap() + "# edited\n";
    std::fs::write(&w, edited).unwrap();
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
    let v = row(&v, "v");
    assert_eq!(v["verdict"], "ERROR");
    assert!(
        v["reason"].as_str().unwrap().contains(
            "`w` has drift MODIFIED, so its rig can't be used: only oughts with drift OK can"
        ),
        "{v}"
    );
}
