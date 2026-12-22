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
            "## Writing",
            "## Reading",
        ],
    );
}
