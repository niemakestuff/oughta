use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn optional_env_var_default() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_P2B_OPTIONAL: str = \"default\"",
            "    return Verdict.Fail(OUGHTA_P2B_OPTIONAL)",
        ),
    );
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "default".into()));
    assert_eq!(
        verdict(p, &[("OUGHTA_P2B_OPTIONAL", "set")]),
        ("FAIL".into(), "set".into())
    );
}
