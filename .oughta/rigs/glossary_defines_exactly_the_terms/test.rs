use crate::helpers::wording::*;

#[test]
fn glossary_defines_exactly_the_terms() {
    let dir = tempfile::tempdir().unwrap();
    let text = stdout(dir.path(), &["help", "guide/glossary"]);
    let terms: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("| **"))
        .filter_map(|l| l.split("** |").next())
        .collect();
    assert_eq!(
        terms,
        [
            "ought",
            "concrete ought",
            "abstract ought",
            "WIP",
            "spec",
            "intent",
            "checked",
            "cue",
            "probe",
            "rig",
            "shared",
            "shared fixture",
            "subject",
            "native tests",
            "reading",
            "verdict",
            "drill",
            "drift",
            "meta-ought",
            "lock",
        ]
    );
    for listed in [
        "`PASS`, `FAIL`, `UNKNOWN`, `ERROR`",
        "`DRILL PASS`, `DRILL FAIL` or `ERROR`",
        "`OK`, `WIP`, `MISSING`, `STALE`, `MODIFIED`, `BROKEN`, `ORPHAN`",
        "`.oughta/oughta.lock`",
        "`.oughta/rigs/<name>/`",
        "`.oughta/shared/`",
    ] {
        assert!(text.contains(listed), "the glossary lacks {listed}");
    }
}
