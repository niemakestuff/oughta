use crate::common;
use crate::helpers::rig_checks::*;
use common::{lock, unlocked};

#[test]
fn drill_probe_call_always_checked() {
    // Cases of None: the drill gate isn't skipped.
    assert_broken(
        "always",
        &drill_rig(", param: int", "Verdict", "None"),
        "set_drill_probe cases must be a list of (input, expected) pairs",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(None, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
        "the drill probe `None` is not a function defined with def",
    );
    // Neither is locked.
    for rig in [
        drill_rig(", param: int", "Verdict", "None"),
        format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(None, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    ] {
        let dir = unlocked("always", &rig);
        let (code, out) = lock(dir.path(), &["x"]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("✗ not locked: x — BROKEN: "), "{out}");
    }
}
