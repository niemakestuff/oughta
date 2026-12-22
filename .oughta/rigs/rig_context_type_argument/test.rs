use crate::helpers::rig_behaviors::*;

#[test]
fn rig_context_type_argument() {
    // In an annotation, at the annotation's line, naming what was written there.
    for (rig, line, why) in [
        (
            "def probe(ctx: ProbeContext[\"a\"]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
            1,
            "ProbeContext[...] takes the store's type, not `\"a\"`",
        ),
        (
            "T = 1\n\ndef probe(ctx: ProbeContext[T]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
            3,
            "ProbeContext[...] takes the store's type, not `T`",
        ),
        (
            "N = 1\n\ndef helper(ctx: Context[5]) -> int:\n    return N\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
            3,
            "Context[...] takes the store's type, not `5`",
        ),
    ] {
        let rig = rig.replace("{PASS_PROBE}", PASS_PROBE);
        assert_broken(
            "always",
            &rig,
            &format!(".oughta/rigs/x/rig.star:{line}: {why}"),
        );
    }
    // Anywhere else, the value it was given.
    assert_broken(
        "always",
        &format!(
            "X = Context[5]\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
        ".oughta/rigs/x/rig.star:1: Context[...] takes the store's type, not `5`",
    );
}
