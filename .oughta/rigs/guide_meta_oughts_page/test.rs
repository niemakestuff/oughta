use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_meta_oughts_page() {
    let text = help("guide/meta-oughts");
    assert_has(
        "guide/meta-oughts",
        &text,
        &[
            "A meta-ought is an ought whose subject is other oughts. It's an ordinary ought",
            "```yaml\n# oughts/meta.yaml",
            "`oughta status --format json` and `oughta history --format json`",
            "ctx.create_context_for_rig(\"NAME\")",
            "subject_root = PATH",
            "never the working tree",
        ],
    );
}
