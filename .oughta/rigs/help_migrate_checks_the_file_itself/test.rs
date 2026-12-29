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
            "1. **Inventory.**",
            "a README's examples, a config, a docs page",
            "probe reads that file",
            "cue watches it too unless the ought is `checked: always`",
            "the probe takes them from the file",
            "only the numbers written in the intent",
            "checks only the copy",
        ],
    );
    let step = text
        .lines()
        .find(|l| l.starts_with("6. "))
        .expect("a step 6");
    assert_teaches("migrate", step, &["Reading them is not changing them"]);
}
