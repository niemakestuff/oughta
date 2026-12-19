use crate::helpers::rig_behaviors::*;

#[test]
fn rig_ctx_typed_context() {
    for ty in ["str", "int"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: {ty}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
            ),
            "must be typed ProbeContext or ProbeContext[T]",
        );
    }
}
