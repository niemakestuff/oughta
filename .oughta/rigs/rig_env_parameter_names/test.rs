use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_env_parameter_names() {
    let dir = setup(
        "always",
        &probe_rig(", OUGHTA_V2: str", "    return Verdict.Fail(OUGHTA_V2)"),
    );
    assert_eq!(
        verdict(dir.path(), &[("OUGHTA_V2", "v")]),
        ("FAIL".into(), "v".into())
    );
    for name in ["Oughta_v", "_OUGHTA", "oughta"] {
        assert_broken(
            "always",
            &probe_rig(&format!(", {name}: str"), "    return Verdict.Pass"),
            &format!("parameter `{name}`"),
        );
    }
}
