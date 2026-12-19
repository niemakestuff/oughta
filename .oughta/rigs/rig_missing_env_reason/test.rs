use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{read, setup};

#[test]
fn rig_missing_env_reason() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_NOPE: str",
            "    print(\"the probe ran\")\n    return Verdict.Pass",
        ),
    );
    let p = dir.path();
    assert_eq!(
        verdict(p, &[]),
        (
            "ERROR".into(),
            "environment variable OUGHTA_NOPE is not set".into()
        )
    );
    assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("the probe ran"));
}
