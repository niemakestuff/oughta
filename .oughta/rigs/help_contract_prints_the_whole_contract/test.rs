use crate::common;
use common::oughta;

#[test]
fn help_contract_prints_the_whole_contract() {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let mut in_code = false;
    let mut headings = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        } else if !in_code && line.starts_with('#') {
            headings.push(line);
        }
    }
    assert_eq!(
        headings,
        [
            "# The rig contract",
            "## Rig layout and `main()`",
            "## Execution",
            "## Rig language: Starlark",
            "### Context",
            "### Environment variables",
            "### Store",
            "### Loading",
            "### Shared fixtures",
            "### Example cues",
            "## Results",
            "## Meta-oughts",
            "## Hashing boundary",
        ]
    );
    for part in [
        "# backups_fresh: \"once a day, in the morning\"",
        "# only_a_to_b: \"every time an import statement is added\"",
        "ctx.create_context_for_rig(\"NAME\")",
        "`oughta` hashes your rig folder",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(
        !text.contains("Implementation notes"),
        "implementer notes aren't printed"
    );
}
