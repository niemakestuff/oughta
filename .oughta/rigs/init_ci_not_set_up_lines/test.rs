use crate::helpers::init_cli_and_guides::*;

#[test]
fn init_ci_not_set_up_lines() {
    let not_set_up =
        "CI: not set up (`oughta init --ci-setup github` adds a GitHub Actions workflow).";
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "CI: not set up, the default (`oughta init --ci-setup github` adds a GitHub Actions workflow).",
        ],
    );
    // A re-run without the flag says it again, without "the default".
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[not_set_up]);
    // A re-run with none says nothing about CI.
    let out = stdout(p, &["init", "--ci-setup", "none"]);
    assert!(!out.contains("CI"), "{out}");

    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--ci-setup", "none"]);
    assert_lines("init", &out, &[not_set_up]);
    assert!(!dir.path().join(WORKFLOW).exists());
}
