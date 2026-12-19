use crate::helpers::rig_behaviors::*;

#[test]
fn rig_annotation_errors_suggest_a_fix() {
    let main = "\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken(
        "always",
        &format!("def probe(ctx) -> Verdict:\n    return Verdict.Pass\n{main}"),
        "as in `ctx: Context`",
    );
    assert_broken(
        "always",
        &format!("def probe(ctx: Context, OUGHTA_X) -> Verdict:\n    return Verdict.Pass\n{main}"),
        "as in `OUGHTA_X: str`",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "as in `param: int`",
    );
    assert_broken(
        "always",
        &format!("def judge(n: int):\n    return Verdict.Pass\n\n{PASS_PROBE}{main}"),
        "as in `def judge(...) -> Verdict:`",
    );
}
