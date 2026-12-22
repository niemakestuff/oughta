use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, write};

#[test]
fn lock_refusal_lines() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third.\n  checked: always\n"),
    );
    write(p, ".oughta/rigs/one/rig.star", "def main(:\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: one — BROKEN: "), "{out}");
    assert!(
        out.contains("✗ not locked: three — no rig yet: build .oughta/rigs/three/rig.star\n"),
        "{out}"
    );
    let dir = project_x(&drill_rig("[(3, Verdict.Pass), (4, Verdict.Fail)]"));
    let (code, out) = lock(dir.path(), &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("✗ not locked: x — drill case 2 expected Fail, got Pass\n"),
        "{out}"
    );
}
