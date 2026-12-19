use crate::helpers::rig_behaviors::*;

#[test]
fn rig_context_type_argument() {
    // Located at the annotation's line, whatever the argument.
    for (rig, line) in [
        (
            "def probe(ctx: ProbeContext[\"a\"]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
            1,
        ),
        (
            "T = 1\n\ndef probe(ctx: ProbeContext[T]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
            3,
        ),
    ] {
        assert_broken("always", rig, &format!(".oughta/rigs/x/rig.star:{line}: "));
    }
    assert_broken(
        "always",
        &format!(
            "X = Context[5]\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
        ".oughta/rigs/x/rig.star:1: Context[...] takes the store's type, not `5`",
    );
}
