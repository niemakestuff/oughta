use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{PASSING_RIG, lock, oughta, read, status_json, write};

#[test]
fn lock_reruns_drill_cases() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    // The drill probe passes unless OUGHTA_DRILL_FAILS is set.
    write(
        p,
        ".oughta/rigs/two/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int, OUGHTA_DRILL_FAILS: str = \"\") -> Verdict:\n    if OUGHTA_DRILL_FAILS or param == 2:\n        return Verdict.Fail(\"told to\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let before = read(p, ".oughta/oughta.lock");
    assert_eq!(status_json(p)["two"]["drift"], "OK");
    // Nothing changed, but lock runs the drill cases of the OK ought again and refuses it.
    let out = oughta(p)
        .arg("lock")
        .env("OUGHTA_DRILL_FAILS", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert_eq!(
        text,
        "✗ not locked: two — drill case 1 expected Pass, got Fail (told to)\n\nNo requirement changes.\n"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    assert_eq!(status_json(p)["two"]["drift"], "OK");
}
