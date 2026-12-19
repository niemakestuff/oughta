use super::*;

#[test]
fn line_diff_marks_removed_and_added_lines() {
    assert_eq!(
        line_diff("a\nb\nc\n", "a\nx\nc\nd\n"),
        ["  a", "- b", "+ x", "  c", "+ d"]
    );
}
