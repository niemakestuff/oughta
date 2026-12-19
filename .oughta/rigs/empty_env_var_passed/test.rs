use crate::common;
use crate::helpers::rig_checks::*;
use common::setup;

#[test]
fn empty_env_var_passed() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_A: str, OUGHTA_B: str = \"default\"",
            "    return Verdict.Fail(\"[%s] [%s]\" % (OUGHTA_A, OUGHTA_B))",
        ),
    );
    let p = dir.path();
    assert_eq!(
        verdict(p, &[("OUGHTA_A", ""), ("OUGHTA_B", "")]),
        ("FAIL".into(), "[] []".into())
    );
}
