use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{lock, read, status_json, write};

#[test]
fn lock_refused_keeps_old_entry() {
    let dir = locked_project();
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    // BROKEN: a rig that doesn't parse.
    write(p, ".oughta/rigs/two/rig.star", "garbage(\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: two — BROKEN:"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    // A mismatched drill case, on a STALE ought.
    write(
        p,
        ".oughta/rigs/two/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("Second thing.", "Second thing, changed."),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: two — drill case"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    assert_eq!(status_json(p)["two"]["drift"], "STALE");
}
