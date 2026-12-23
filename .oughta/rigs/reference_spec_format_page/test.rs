use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn reference_spec_format_page() {
    let text = help("reference/spec-format");
    assert_has(
        "reference/spec-format",
        &text,
        &[
            "Every `*.yaml` file is an ought",
            "Every directory under `oughts/` is an abstract ought",
            "| `intent` | non-empty string | required |",
            "| `checked` | non-empty string | required | must be absent |",
            "| `wip` | `true` or `false` | optional | optional |",
            "Names match `[a-z0-9_]+`.",
            "Names are unique across the whole spec",
            "`con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`",
            "trimming and collapsing internal whitespace",
            "`wip: true` on an ought makes it and everything under it WIP.",
            "A WIP ought is never read and gets no lock entry.",
            "Output lists directories and files in path order, and children in file order.",
        ],
    );
}
