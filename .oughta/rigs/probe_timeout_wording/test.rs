use crate::helpers::rig_behaviors::*;

#[test]
fn probe_timeout_wording() {
    for timeout in ["0", "-1"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = {timeout})\n"
            ),
            "main(): .oughta/rigs/x/rig.star:5: timeout_in_ms must be a positive integer",
        );
    }
}
