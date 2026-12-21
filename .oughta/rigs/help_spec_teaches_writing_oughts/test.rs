use crate::helpers::agents::*;

#[test]
fn help_spec_teaches_writing_oughts() {
    let text = help("spec");
    assert_teaches(
        "spec",
        &text,
        &[
            "**Concrete ought:**",
            "**Abstract ought:**",
            "Break it into children",
            "Writing checkable oughts",
            "Workflows",
            "it's guidance",
            "## Names",
            "`wip` while planning",
            "A WIP ought can have neither `when` nor children yet",
            "Write why an ought exists in a YAML comment above it",
            "Changing a comment never makes an ought `STALE`",
            "Write only a reason someone gave, never a guessed one",
            "never from here",
        ],
    );
}
