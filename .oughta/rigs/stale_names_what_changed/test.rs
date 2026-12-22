use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, drift_of, lock, oughta, status_json, write};
use serde_json::json;

#[test]
fn stale_says_what_changed() {
    let dir = crate::helpers::drift::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replace("First thing.", "First thing, changed."),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "STALE");
    assert_eq!(s["one"]["needs"], serde_json::json!(["probe"]));
    // Changing checked: a rig with a cue, then a new `checked`.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        crate::helpers::drift::CUE_RIG,
    );
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replacen("checked: always", "checked: hourly", 1),
    );
    lock(p, &["one"]);
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replacen("checked: always", "checked: every two hours", 1),
    );
    assert_eq!(status_json(p)["one"]["needs"], serde_json::json!(["cue"]));
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, "oughts/top.yaml", crate::helpers::drift::SPEC);
    lock(p, &["one"]);
    // Reformatting the prose changes nothing.
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replace("First thing.", ">\n    First\n    thing."),
    );
    assert_eq!(drift_of(p, "one"), "OK");
    // Toggling wip on and off never makes an ought stale.
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replace("First thing.", "First thing.\n  wip: false"),
    );
    assert_eq!(drift_of(p, "one"), "OK");
}

#[test]
fn stale_names_what_changed() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: Top.\none:\n  intent: First thing.\n  checked: every hour\n";
    write(p, "oughts/top.yaml", spec);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        crate::helpers::drift_states::CUE_RIG,
    );
    assert_eq!(lock(p, &[]).0, 0);
    for (from, to, what, needs) in [
        ("First", "Changed", "intent changed", json!(["probe"])),
        ("hour", "day", "checked changed", json!(["cue"])),
        (
            "First thing.\n  checked: every hour",
            "New.\n  checked: every day",
            "intent and checked changed",
            json!(["cue", "probe"]),
        ),
    ] {
        write(p, "oughts/top.yaml", &spec.replace(from, to));
        let s = status_json(p);
        assert_eq!(s["one"]["drift"], "STALE");
        assert_eq!(s["one"]["needs"], needs, "{what}");
        let line = line_of(&status_text(p), "one");
        assert!(line.contains(&format!("{what} since lock")), "{line}");
        let out = oughta(p).arg("run").output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(&format!("its {what} since it was locked")),
            "{text}"
        );
    }
}
