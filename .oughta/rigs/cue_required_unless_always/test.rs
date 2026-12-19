use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn cue_required_unless_always() {
    let cue = "def cue(ctx: CueContext) -> bool:\n    return True\n";
    assert_broken(
        "always",
        &format!("{cue}{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"),
        "remove .cue",
    );
    assert_broken(
        "hourly",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"),
        "add .cue",
    );
    let dir = setup(
        "hourly",
        &format!("{cue}{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
