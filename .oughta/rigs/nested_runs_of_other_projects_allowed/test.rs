use crate::common;
use crate::helpers::rig::*;
use common::{oughta, setup};

#[test]
fn nested_runs_of_other_projects_are_allowed() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass"));
    let p = dir.path();
    let other = tempfile::tempdir().unwrap();
    for args in [
        &["run"][..],
        &["drill"],
        &["lock"],
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", other.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
    }
    // The same project, spelled differently, is refused.
    let spelled = if cfg!(windows) {
        p.to_string_lossy().to_uppercase()
    } else {
        format!("{}/.oughta/..", p.display())
    };
    for args in [
        &["run"][..],
        &["drill"],
        &["lock"],
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", &spelled)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?} {spelled}: {out:?}");
    }
}
