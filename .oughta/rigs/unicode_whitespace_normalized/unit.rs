use super::*;

#[test]
fn unicode_whitespace_normalized() {
    // A no-break space and an ideographic space are whitespace; a zero-width space isn't.
    assert_eq!(normalize("\u{a0}a\u{a0}b\u{3000}c\u{3000}"), "a b c");
    assert_eq!(prose("a\u{a0}b"), prose("a b"));
    assert_eq!(prose("a\u{3000}b"), prose("a b"));
    assert_ne!(prose("a\u{200b}b"), prose("a b"));
    assert_ne!(prose("a\u{200b}b"), prose("ab"));
}
