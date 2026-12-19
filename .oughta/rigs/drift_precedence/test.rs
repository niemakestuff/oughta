use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, drift_of, write};

#[test]
fn drift_precedence() {
    // STALE beats MODIFIED: a hand-edited rig on a stale ought shows as STALE.
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    write(p, "oughts/top.yaml", &SPEC.replace("First", "Changed"));
    assert_eq!(drift_of(p, "one"), "STALE");
    // MISSING beats STALE and MODIFIED: an ought with no lock entry is MISSING.
    write(p, "oughts/top.yaml", &SPEC.replace("one:", "three:"));
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/three")).unwrap();
    assert_eq!(drift_of(p, "three"), "MISSING");
    // BROKEN beats MISSING and STALE.
    write(p, ".oughta/rigs/three/rig.star", "def probe(:\n");
    assert_eq!(drift_of(p, "three"), "BROKEN");
    write(p, ".oughta/rigs/two/rig.star", "def probe(:\n");
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("one:", "three:").replace("Second", "Other"),
    );
    assert_eq!(drift_of(p, "two"), "BROKEN");
    // WIP beats everything.
    write(
        p,
        "oughts/top.yaml",
        &SPEC
            .replace("one:", "three:")
            .replace("Second thing.", "Other.\n  wip: true"),
    );
    assert_eq!(drift_of(p, "two"), "WIP");
}
