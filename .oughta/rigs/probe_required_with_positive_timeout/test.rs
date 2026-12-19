use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn probe_is_required_with_a_positive_timeout() {
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig()\n"),
        "no probe",
    );
    for timeout in ["0", "-5"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = {timeout})\n"
            ),
            "positive",
        );
    }
    // A mistyped argument is caught by the static check, before anything runs.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = \"5\")\n"
        ),
        "BROKEN",
    );
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 5000)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
