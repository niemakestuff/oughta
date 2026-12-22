use crate::helpers::agents::*;

#[test]
fn help_migrate_reads_moved_tests_against_intent() {
    let text = help("migrate");
    let line = text
        .lines()
        .find(|l| l.contains("move the test into the rig folder"))
        .expect("`oughta help migrate` says nothing about moving a test into the rig folder");
    assert_in_order(
        "migrate",
        line,
        &[
            "move the test into the rig folder",
            "read each of its assertions against the ought's intent",
            "more, less or the opposite of the intent",
            "a conflict",
            "ask the human",
            "before locking",
        ],
    );
}
