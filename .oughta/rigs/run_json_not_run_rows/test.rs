use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn run_json_not_run_rows() {
    let dir = project(
        &spec(&[("m", "always"), ("l", "always")], ""),
        &[("m", PASSING_RIG), ("l", PASSING_RIG), ("w", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["l"]);
    let wip = "w:\n  intent: W.\n  checked: always\n  wip: true\n";
    write(
        p,
        "oughts/t.yaml",
        &spec(&[("m", "always"), ("l", "always")], wip).replace(
            "l.\n  checked: always\n",
            "l.\n  checked: always\n  wip: true\n",
        ),
    );
    let (_, v) = json(p, &["run", "m", "l", "w"]);
    let m = row(&v, "m");
    assert_eq!(
        keys(m),
        [
            "name", "drift", "passing", "result", "code", "message", "detail"
        ]
    );
    assert_eq!(m["code"], "E0201");
    assert_eq!(
        m["message"],
        "m is MISSING: its rig isn't locked yet. Check it with its drill cases: oughta drill m --drift MISSING, then run: oughta lock m"
    );
    let l = row(&v, "l");
    assert_eq!(
        (l["result"].as_str(), l["code"].as_str()),
        (Some("not_run"), Some("E0202"))
    );
    assert_eq!(
        l["message"],
        "l is WIP but still locked, so it counts as not passing. Run: oughta lock l"
    );
    assert_eq!(l["detail"], "(still locked: run oughta lock)");
    // A WIP ought with no lock entry: nothing to explain.
    let w = row(&v, "w");
    assert_eq!(keys(w), ["name", "drift", "passing", "result"], "{w}");
    assert_eq!(w["result"], "not_run");
}
