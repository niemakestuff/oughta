use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_wrong_return_type_at_runtime() {
    let cue = format!(
        "{ANY_OF}def cue(ctx: CueContext) -> bool:\n    return any_of(\"yes\")\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
    );
    let dir = setup("hourly", &cue);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "Value `yes` of type `string` does not match the type annotation `bool` for return type"
        ),
        "{reason}"
    );
    assert_error(
        &probe_rig("", "    return any_of(1)"),
        "Value `1` of type `int` does not match the type annotation `Verdict` for return type",
    );
}
