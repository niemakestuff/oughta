use crate::common;
use crate::helpers::audit::*;
use common::oughta;

#[test]
fn commands_that_load_the_project_validate_and_help_and_init_dont() {
    let dir = common::project();
    let p = dir.path();
    audit(p, NAME, &LOG.replace("summary:", "extra: 1\nsummary:"));
    for args in [
        &["run"][..],
        &["drill"],
        &["status"],
        &["lock"],
        &["history"],
    ] {
        let out = oughta(p).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0601: "));
    }
    oughta(p).arg("help").assert().success();
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
}
