use crate::helpers::agents::*;

#[test]
fn help_migrate_checks_the_file_itself() {
    let text = help("migrate");
    let line = text
        .lines()
        .find(|l| l.contains("A claim about a file"))
        .expect("`oughta help migrate` says nothing about a claim about a file");
    assert_teaches(
        "migrate",
        line,
        &[
            "a readme's examples, a config, a docs page",
            "the probe reads that file",
            "the cue watches it too",
            "A copy in the rig folder checks only the copy",
        ],
    );
}
