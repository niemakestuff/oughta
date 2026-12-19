use crate::helpers::rig_runtime::*;

#[test]
fn unmatched_parameter_wording() {
    assert_broken(
        "always",
        &probe_rig(", value: str", "    return Verdict.Pass"),
        "parameter `value` of the probe `probe` matches nothing: oughta passes only `ctx` and UPPERCASE environment variables",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: ProbeContext, param: int, other: str) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
        "parameter `other` of the drill probe `case` matches nothing: oughta passes only `ctx`, `param` and UPPERCASE environment variables",
    );
}
