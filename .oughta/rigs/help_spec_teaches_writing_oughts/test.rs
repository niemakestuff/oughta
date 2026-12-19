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
            "never from here",
        ],
    );
}
