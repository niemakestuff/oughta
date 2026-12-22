use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_oughts_and_prose_page() {
    let text = help("guide/oughts-and-prose");
    assert_has(
        "guide/oughts-and-prose",
        &text,
        &[
            "An ought with a `checked` is **concrete**",
            "An ought without a `checked` is **abstract**",
            "```yaml\n# oughts/",
            "The spec holds only three fields: `intent`",
            "Nothing in it says how to check",
            "Names are unique across the whole spec",
            "moving an ought to another file or directory changes nothing else",
        ],
    );
}
