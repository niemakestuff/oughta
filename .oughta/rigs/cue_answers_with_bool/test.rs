use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn cue_answers_with_a_bool() {
    let rig = |ret: &str, value: &str| {
        format!(
            "def cue(ctx: CueContext) -> {ret}:\n    return {value}\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        )
    };
    let dir = setup("hourly", &rig("bool", "True"));
    assert_eq!(run_x(dir.path(), &[], &[]).1["result"], "read");
    let dir = setup("hourly", &rig("bool", "False"));
    let (_, row) = run_x(dir.path(), &[], &[]);
    assert_eq!(row["result"], "skipped", "{row}");
    // Only the exact type will do: a union or typing.Any that includes it is BROKEN too.
    for (ret, value) in [
        ("str", "\"yes\""),
        ("bool | None", "True"),
        ("typing.Any", "True"),
    ] {
        assert_broken("hourly", &rig(ret, value), "must be declared `-> bool`");
    }
    for (ret, value) in [
        ("bool", "True"),
        ("Verdict | None", "Verdict.Pass"),
        ("typing.Any", "Verdict.Pass"),
    ] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: ProbeContext) -> {ret}:\n    return {value}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "must be declared `-> Verdict`",
        );
    }
}
