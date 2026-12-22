use crate::helpers::agents::*;

#[test]
fn rust_cookbook_runs_the_test_target_once() {
    let text = help("cookbook/rust_code");
    let line = text
        .lines()
        .find(|l| l.contains("SharedFixture"))
        .expect("a tip on a shared fixture");
    assert_teaches(
        "cookbook/rust_code",
        line,
        &[
            "several rigs",
            "`.oughta/shared/`",
            "runs the test target once per run",
            "each rig judges its own tests",
        ],
    );
}
