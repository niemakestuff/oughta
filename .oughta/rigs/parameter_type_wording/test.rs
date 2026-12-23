use crate::helpers::rig_checks::*;

#[test]
fn parameter_type_wording() {
    assert_broken(
        "always",
        "def probe(ctx: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "parameter `ctx` of the probe `probe` must be typed ProbeContext or ProbeContext[T], not int",
    );
    // Another role's context: the same store type in the right one.
    assert_broken(
        "always",
        "def probe(ctx: CueContext[str]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "parameter `ctx` of the probe `probe` must be typed ProbeContext[str], not CueContext[str]",
    );
    assert_broken(
        "always",
        &probe_rig(", OUGHTA_PORT: int", "    return Verdict.Pass"),
        "parameter `OUGHTA_PORT` of `probe` is an environment variable, so it must be typed str",
    );
}
