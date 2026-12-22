use crate::common;
use crate::helpers::run_behaviors::*;
use common::write;
use serde_json::Value;

const NOTE: &str = "note: the probe ran tests outside the rig folder (`test-rotate-backups.sh`, `pytest`), which can be weakened without drift: check the behavior in the rig, or move the tests into the rig folder (`oughta help rig`); an ought about the test suite itself can ignore this";

/// A probe that runs the project's test script twice and pytest once, whatever they do, then
/// returns `verdict`.
fn runs_tests(verdict: &str) -> String {
    rig(&format!(
        "    ctx.run_command([\"sh\", \"test-rotate-backups.sh\"])\n    ctx.run_command([\"sh\", \"test-rotate-backups.sh\"])\n    ctx.run_command([\"pytest\", \"-q\"])\n    print(\"ran\")\n    return {verdict}"
    ))
}

#[test]
fn outside_tests_line_under_the_reading() {
    let dir = project(
        &spec(
            &[
                ("passes", "always"),
                ("fails", "always"),
                ("clean", "always"),
            ],
            "",
        ),
        &[
            ("passes", &runs_tests("Verdict.Pass")),
            ("fails", &runs_tests("Verdict.Fail(\"rotation kept 8\")")),
            (
                "clean",
                &rig("    ctx.run_command([\"sh\", \"rotate.sh\"])\n    return Verdict.Pass"),
            ),
        ],
    );
    let p = dir.path();
    write(p, "test-rotate-backups.sh", "exit 0\n");
    write(p, "rotate.sh", "exit 0\n");
    locked(p, &[]);

    // Once under the reading, after the reason and before the output.
    let o = go(p, &["run", "passes", "clean"]);
    assert_eq!(o.code, 0, "{}", o.stdout);
    let (_, after) = line_of(&o.stdout, "✓", "PASS", "passes");
    assert_eq!(after[0].trim(), NOTE, "{}", o.stdout);
    assert_eq!(o.stdout.matches("note: ").count(), 1, "{}", o.stdout);
    let o = go(p, &["run", "fails"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (_, after) = line_of(&o.stdout, "✗", "FAIL", "fails");
    assert_eq!(
        after[..3].iter().map(|l| l.trim()).collect::<Vec<_>>(),
        ["rotation kept 8", NOTE, "output:"],
        "{}",
        o.stdout
    );

    // JSON: the items, empty when none; the verdicts as without them.
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(
        row(&v, "passes")["outside_tests"],
        serde_json::json!(["test-rotate-backups.sh", "pytest"])
    );
    assert_eq!(row(&v, "passes")["verdict"], "PASS");
    assert_eq!(row(&v, "passes")["passing"], true);
    assert_eq!(
        row(&v, "fails")["outside_tests"],
        serde_json::json!(["test-rotate-backups.sh", "pytest"])
    );
    assert_eq!(row(&v, "clean")["outside_tests"], Value::Array(Vec::new()));
}
