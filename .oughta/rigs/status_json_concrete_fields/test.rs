use crate::common;
use crate::helpers::workflow::*;
use common::{PASSING_RIG, oughta, write};

#[test]
fn status_json_concrete_fields() {
    let dir = locked_project();
    let p = dir.path();
    let base = [
        "name", "kind", "parent", "drift", "verdict", "intent", "checked",
    ];
    // Unread, its human line says not read yet; read, it shows only the reading time.
    let unread = entry(&status(p, &[]), "one");
    let mut with_detail = base.to_vec();
    with_detail.push("detail");
    assert_eq!(keys(&unread), with_detail);
    assert!(
        oughta(p)
            .args(["run", "one"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let ok = entry(&status(p, &[]), "one");
    assert_eq!(keys(&ok), base);
    // MISSING and STALE add needs and rig_exists; MODIFIED and BROKEN only rig_exists; WIP neither.
    // Each of these but WIP without via or a lock entry ends with detail.
    let spec = format!(
        "{}three:\n  intent: Third thing.\n  checked: always\nfour:\n  intent: Fourth.\n  checked: always\n  wip: true\n",
        SPEC.replace("Second thing.", "Second thing, changed.")
    );
    write(p, "oughts/top.yaml", &spec);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let doc = status(p, &[]);
    let mut with_both = base.to_vec();
    with_both.extend(["needs", "rig_exists", "detail"]);
    let mut with_rig = base.to_vec();
    with_rig.extend(["rig_exists", "detail"]);
    for (name, drift, expected) in [
        ("one", "MODIFIED", &with_rig),
        ("two", "STALE", &with_both),
        ("three", "MISSING", &with_both),
        ("four", "WIP", &base.to_vec()),
    ] {
        let e = entry(&doc, name);
        assert_eq!(e["drift"], drift, "{e}");
        assert_eq!(keys(&e), *expected, "{e}");
    }
    write(p, ".oughta/rigs/one/rig.star", "def main(:\n");
    let e = entry(&status(p, &[]), "one");
    assert_eq!(
        (e["drift"].as_str(), keys(&e)),
        (
            Some("BROKEN"),
            with_rig.iter().map(|k| k.to_string()).collect::<Vec<_>>()
        )
    );
}
