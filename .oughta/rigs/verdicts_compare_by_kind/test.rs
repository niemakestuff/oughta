use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn verdicts_compare_by_kind() {
    let body = "    f = Verdict.Fail(\"why\")\n    u = Verdict.Unknown(\"offline\")\n    p = Verdict.Pass\n    return Verdict.Fail(\"%s %s %s %s %r\" % (f.kind == Verdict.Fail, f.reason, u.kind == Verdict.Unknown, p.kind == Verdict.Pass, p.reason))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True why True True \"\"".into())
    );
    // Comparing a Verdict with a kind using == is a type error, never silently False.
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    f = Verdict.Fail(\"why\")
    if f == Verdict.Fail:
        return Verdict.Pass
    return Verdict.Fail(\"not equal\")",
        ),
        "rig.star:3",
    );
    // Verdict.Pass is a verdict too: a verdict equals it exactly when it passes, statically typed
    // Verdict or not.
    let rig = "def judge(ok: bool) -> Verdict:
    return Verdict.Pass if ok else Verdict.Fail(\"no\")

def probe(ctx: ProbeContext) -> Verdict:
    f = judge(False)
    p = judge(True)
    return Verdict.Fail(\"%s %s %s %s\" % (f == Verdict.Pass, f != Verdict.Pass, p == Verdict.Pass, p != Verdict.Pass))

def main() -> Rig:
    return Rig().probe(probe)
";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "False True True False".into())
    );
    // Pass takes no reason.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Pass(\"x\")"),
        "can't be called",
    );
}
