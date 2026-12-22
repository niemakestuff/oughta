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
        "the rig has no probe: add .probe(function) in main()",
    );
    let cue = "def cue(ctx: CueContext) -> bool:\n    return True\n\n";
    assert_broken(
        "always",
        &format!("{cue}{}", main("Rig().cue(cue).probe(probe)")),
        "the rig has a cue, but its ought is `checked: always`: remove .cue(...)",
    );
    assert_broken(
        "hourly",
        &main("Rig().probe(probe)"),
        "the rig has no cue, but its ought isn't `checked: always`: add .cue(function)",
    );
    assert_broken(
        "always",
        &main("Rig().probe(probe).probe(probe)"),
        "Rig.probe is called twice; each method at most once",
    );
}
