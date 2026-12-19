use crate::helpers::rig_checks::*;

#[test]
fn drill_param_missing_wording() {
    assert_broken(
        "always",
        &drill_rig("", "Verdict", "[(1, Verdict.Pass), (2, Verdict.Fail)]"),
        "the drill probe `case` needs a parameter named `param` for each case's input",
    );
}
