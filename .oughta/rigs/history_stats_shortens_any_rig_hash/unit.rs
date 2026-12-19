use super::*;

#[test]
fn short_hashes_never_split_a_character() {
    assert_eq!(short("sha256:0123456789abcdef"), "0123456789ab");
    assert_eq!(short("sha256:aéééééé"), "aéééééé");
    assert_eq!(short("ééééééééééééééé"), "éééééééééééé");
    assert_eq!(short("abc"), "abc");
}
