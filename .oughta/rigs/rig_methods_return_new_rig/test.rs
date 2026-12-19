use crate::common;
use crate::helpers::rig_runtime::*;
use common::{oughta, setup};

#[test]
fn rig_methods_return_new_rig() {
    // A method's result dropped: the Rig it was called on has no probe.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig()\n    r.set_probe(probe)\n    return r\n"
        ),
        "the rig has no probe",
    );
    // The original stays without a probe, so giving it one again isn't a second call.
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig()\n    with_probe = r.set_probe(probe)\n    r.set_probe(probe)\n    return with_probe\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // The same for .set_cue: a dropped result adds no cue.
    assert_broken(
        "hourly",
        &format!(
            "def cue(ctx: CueContext) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig().set_probe(probe)\n    r.set_cue(cue)\n    return r\n"
        ),
        "the rig has no cue",
    );
    // And for .set_drill_probe: called twice on the original, never twice on one Rig, and the
    // returned Rig has no drill cases (they would fail, and the lock with them).
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    return Verdict.Fail(\"ran\")\n\ndef main() -> Rig:\n    r = Rig().set_probe(probe)\n    r.set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n    r.set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n    return r\n"
        ),
    );
    let out = oughta(dir.path()).arg("drill").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}
