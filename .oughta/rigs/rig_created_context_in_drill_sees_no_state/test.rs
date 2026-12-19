use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, write};

#[test]
fn rig_created_context_in_drill_sees_no_state() {
    let x = "def probe(ctx: ProbeContext[int]) -> Verdict:\n    ctx.write_store(5)\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let meta = "def seen(ctx: Context) -> bool:\n    c = ctx.create_context_for_rig(\"x\")\n    return c.read_store() != None or c.previous_reading != None\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    if seen(ctx):\n        return Verdict.Fail(\"saw x's state\")\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: bool) -> Verdict:\n    if param and not seen(ctx):\n        return Verdict.Pass\n    return Verdict.Fail(\"saw x's state, or param is False\")\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(True, Verdict.Pass), (False, Verdict.Fail)])\n";
    let dir = pair(x, meta);
    let p = dir.path();
    run_row(p, "x", &["x", "--drift", "MISSING"], &[]);
    assert!(p.join(".oughta/rigs/x/state/store.json").exists());
    assert_eq!(lock(p, &[]).0, 0);
    run_row(p, "x", &["x"], &[]);
    // A reading sees x's state; a drill and lock's drill gate don't.
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["reason"], "saw x's state", "{row}");
    let (code, out) = drill(p, &["meta"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("DRILL PASS"), "{out}");
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!("{meta}# changed\n"),
    );
    let (code, out) = lock(p, &["meta"]);
    assert_eq!(code, 0, "{out}");
}
