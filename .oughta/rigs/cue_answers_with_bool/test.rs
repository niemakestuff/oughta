use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn cue_answers_with_a_bool() {
    let rig = |ret: &str, value: &str| {
        format!(
            "def cue(ctx: CueContext) -> {ret}:\n    return {value}\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
        )
    };
    let dir = setup("hourly", &rig("bool", "True"));
    assert_eq!(run_x(dir.path(), &[], &[]).1["result"], "read");
    let dir = setup("hourly", &rig("bool", "False"));
    let (_, row) = run_x(dir.path(), &[], &[]);
    assert_eq!(row["result"], "skipped", "{row}");
    assert_broken(
        "hourly",
        &rig("str", "\"yes\""),
        "must be declared `-> bool`",
    );
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> bool:\n    return True\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "must be declared `-> Verdict`",
    );
}
