use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_drift_and_locking_page() {
    let text = help("guide/drift-and-locking");
    for drift in [
        "OK", "WIP", "MISSING", "STALE", "MODIFIED", "BROKEN", "ORPHAN",
    ] {
        assert!(text.contains(&format!("\n| `{drift}` | ")), "{drift} row");
    }
    assert_has(
        "guide/drift-and-locking",
        &text,
        &[
            "Only `OK` oughts are read by default.",
            "`oughta lock` makes the lock match the spec and rigs.",
            "Locking means \"this rig matches this intent\", not \"it passes\".",
            "Reformatting prose doesn't cause drift",
            "Toggling `wip` doesn't make an ought `STALE`.",
            "Moving an ought to another file or directory changes nothing",
        ],
    );
}
