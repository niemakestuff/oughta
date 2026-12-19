use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_verdict_equality() {
    let body = "    a = Verdict.Fail(\"a\")\n    return Verdict.Fail(\"%s %s %s %s %s %s\" % (a == Verdict.Fail(\"a\"), a == Verdict.Fail(\"b\"), a == Verdict.Unknown(\"a\"), Verdict.Pass == Verdict.Pass, any_of(Verdict.Fail) == Verdict.Unknown, a == any_of(\"a\")))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]).1,
        "True False False True False False"
    );
}
