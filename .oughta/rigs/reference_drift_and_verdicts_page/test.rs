use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn reference_drift_and_verdicts_page() {
    let text = help("reference/drift-and-verdicts");
    for drift in [
        "OK", "WIP", "MISSING", "STALE", "MODIFIED", "BROKEN", "ORPHAN",
    ] {
        assert!(text.contains(&format!("\n| `{drift}` | ")), "{drift} row");
    }
    for verdict in ["PASS", "FAIL", "UNKNOWN", "ERROR"] {
        assert!(
            text.contains(&format!("\n| `{verdict}` | ")),
            "{verdict} row"
        );
    }
    for exit in ["0", "1", "2", "3", "130"] {
        assert!(text.contains(&format!("\n| {exit} | ")), "exit {exit} row");
    }
    assert_has(
        "reference/drift-and-verdicts",
        &text,
        &[
            "| Drift | Condition | Needed action |",
            "the first of these is reported: `WIP`, `BROKEN`, `MISSING`, `STALE`, `MODIFIED`",
            "What counts, for each selected concrete ought",
            "nothing checked",
        ],
    );
}
