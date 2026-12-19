use crate::common;
use common::{drift_of, lock, write};

#[test]
fn lock_needs_no_second_run() {
    let dir = common::project();
    let p = dir.path();
    // `early` and `loads` come before `late` in the spec, and their drill cases need `late` OK.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\n\nearly:\n  intent: E.\n  when: always\n\nloads:\n  intent: L.\n  when: always\n\nlate:\n  intent: L.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/late/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let needs_late = |head: &str, call: &str| {
        format!(
            "{head}def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    {call}\n    return Verdict.Pass if param == 1 else Verdict.Fail(\"no\")\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    write(
        p,
        ".oughta/rigs/early/rig.star",
        &needs_late("", "ctx.create_context_for_rig(\"late\")"),
    );
    write(
        p,
        ".oughta/rigs/loads/rig.star",
        &needs_late(
            "load(\"rig:late\", late_probe = \"probe\")\n\n",
            "late_probe(ctx.create_context_for_rig(\"late\"))",
        ),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    for name in ["early", "loads", "late"] {
        assert_eq!(drift_of(p, name), "OK", "{name}: {out}");
    }
}
