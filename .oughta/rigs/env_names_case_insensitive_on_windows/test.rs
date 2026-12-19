use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn environment_names_match_case_insensitively_on_windows() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_MIXED: str",
            "    return Verdict.Fail(OUGHTA_MIXED)",
        ),
    );
    let (v, reason) = verdict(dir.path(), &[("Oughta_Mixed", "m")]);
    if cfg!(windows) {
        assert_eq!((v.as_str(), reason.as_str()), ("FAIL", "m"));
    } else {
        assert_eq!(v, "ERROR");
        assert!(reason.contains("OUGHTA_MIXED"), "{reason}");
    }
}
