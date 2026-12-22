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
            "A WIP ought can have neither `checked` nor children yet",
            "Write why an ought exists in a YAML comment above it",
            "Changing a comment never makes an ought `STALE`",
            "The comment is optional, and most oughts have none: write it when a reason was given, never a guessed one",
            "Don't ask for a reason, unless the human wants one for every ought",
            "never from here",
        ],
    );
}
