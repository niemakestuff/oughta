use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_lambdas_and_top_level_statements() {
    let main = "\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nF = lambda n: n\n{main}"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nif True:\n    N = 1\n{main}"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nfor n in [1]:\n    N = n\n{main}"),
        "BROKEN",
    );
    // Keyword-only parameters are allowed.
    let rig = format!(
        "def judge(n: int, *, limit: int = 10) -> Verdict:\n    if n > limit:\n        return Verdict.Fail(\"%d over %d\" % (n, limit))\n    return Verdict.Pass\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return judge(12, limit = 11)\n{main}"
    );
    let dir = setup("always", &rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "12 over 11".into())
    );
}
