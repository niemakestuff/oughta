use super::*;

#[test]
fn normalization_collapses_whitespace() {
    assert_eq!(normalize("  a \n\t b  c\n"), "a b c");
    assert_eq!(prose("a  b"), prose("a\nb"));
    assert_ne!(prose("a b"), prose("ab"));
    assert!(is_hash(&prose("x")));
    assert!(!is_hash("sha256:XYZ"));
}
