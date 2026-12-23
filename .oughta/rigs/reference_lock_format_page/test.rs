use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn reference_lock_format_page() {
    let text = help("reference/lock-format");
    assert_has(
        "reference/lock-format",
        &text,
        &[
            "format_version: 2\noughts:\n  only_a_to_b:\n    intent_hash: ",
            "    checked_hash: ",
            "    rig_hash: ",
            "The lock holds only hashes",
            "`.oughta/shared/`, then the rig folder, then the folders of every rig it loads",
            "in ought-name order",
            "Each group is sorted by path",
            "Oughts are sorted by name, fields in a fixed order, one per line, no timestamps",
            "`oughta lock` takes `.oughta/run.guard` exclusively. If runs are in progress, it exits 2",
            "Merge-conflict markers, unknown fields, an entry whose name isn't an ought name (lowercase letters, digits and `_`) or a malformed hash: exit 2.",
            "A lock with a newer `format_version` than this `oughta` supports is refused",
            "A lock with an older format version is never read (E0504)",
            "A missing lock is an empty lock: every concrete ought is `MISSING`.",
        ],
    );
}
