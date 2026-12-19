use crate::common;
use common::{PASSING_RIG, lock, oughta, write};

#[test]
fn lock_handles_loaded_rigs_first() {
    // `meta` comes first in the spec; its drill cases use the rig it loads, `x`.
    let make = || {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            "intent: t\nmeta:\n  intent: M.\n  when: always\nx:\n  intent: X.\n  when: always\n",
        );
        write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
        write(
            p,
            ".oughta/rigs/meta/rig.star",
            "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return other(ctx.create_context_for_rig(\"x\"))\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    v = other(ctx.create_context_for_rig(\"x\"))\n    if param == 1:\n        return v\n    return Verdict.Fail(\"case %d\" % param)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        );
        dir
    };
    let dir = make();
    let p = dir.path();
    // Alone, meta can't be locked: the rig it uses isn't locked yet.
    let (code, out) = lock(p, &["meta"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("drift MISSING"), "{out}");
    for targets in [&[][..], &["meta", "x"][..], &["t"][..]] {
        let dir = make();
        let p = dir.path();
        let (code, out) = lock(p, targets);
        assert_eq!(code, 0, "{targets:?}: {out}");
        let x = out.find("✓ locked: x").expect("x locked");
        let meta = out.find("✓ locked: meta").expect("meta locked");
        assert!(x < meta, "{out}");
        assert_eq!(
            oughta(p).arg("run").output().unwrap().status.code(),
            Some(0)
        );
    }
}
