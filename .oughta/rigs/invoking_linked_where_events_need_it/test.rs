use crate::helpers::agents::*;

/// The part of `text` from `start` to the next second-level heading.
fn section<'a>(text: &'a str, start: &str) -> &'a str {
    let at = text.find(start).unwrap_or_else(|| panic!("no {start}"));
    let rest = &text[at + start.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

#[test]
fn invoking_linked_where_events_need_it() {
    let rig = help("rig");
    assert_teaches(
        "rig",
        section(&rig, "\n## Cues\n"),
        &["`oughta help cookbook/invoking`"],
    );
    let spec = help("spec");
    let after = section(&spec, "checked: before every push");
    let block_end = after.find("```\n").expect("the example's block ends");
    let next = &after[block_end + 4..];
    let paragraph = next.trim_start().split("\n\n").next().unwrap();
    assert_teaches(
        "spec",
        paragraph,
        &[
            "`checked: before every push`",
            "`oughta help cookbook/invoking`",
        ],
    );
}
