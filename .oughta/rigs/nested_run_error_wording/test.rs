use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, oughta};

#[test]
fn nested_run_error_wording() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    for args in [
        &["run"][..],
        &["drill"][..],
        &["lock"][..],
        &["init"][..],
        &["init", "--agents-md", "no", "--ci-setup", "none"][..],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", p)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!(
                "E0103: `oughta {}` refuses to run inside a rig of the same project (OUGHTA_IS_RUNNING names this project). Load the rig with `load(\"rig:NAME\", ...)` instead\n",
                args[0]
            )
        );
    }
}
