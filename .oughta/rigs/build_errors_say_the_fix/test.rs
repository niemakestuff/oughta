use crate::helpers::rig_runtime::*;

#[test]
fn build_errors_say_the_fix() {
    let main = |body: &str| format!("{PASS_PROBE}\ndef main() -> Rig:\n    return {body}\n");
    assert_broken(
        "always",
        PASS_PROBE,
        "rig.star has no main(); it must return the rig: `def main() -> Rig:`",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> int:\n    return 1\n"),
        "main() must return a Rig, not `1`",
    );
    assert_broken(
        "always",
        &main("Rig()"),
        "the rig has no probe: add .set_probe(function) in main()",
    );
    let cue = "def cue(ctx: CueContext) -> bool:\n    return True\n\n";
    assert_broken(
        "always",
        &format!("{cue}{}", main("Rig().set_cue(cue).set_probe(probe)")),
        "the rig has a cue, but its ought's when is `always`: remove .set_cue(...)",
    );
    assert_broken(
        "hourly",
        &main("Rig().set_probe(probe)"),
        "the rig has no cue, but its ought's when isn't `always`: add .set_cue(function)",
    );
    assert_broken(
        "always",
        &main("Rig().set_probe(probe).set_probe(probe)"),
        "Rig.set_probe is called twice; each method at most once",
    );
}
