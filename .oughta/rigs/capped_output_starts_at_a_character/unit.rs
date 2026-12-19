use super::*;

#[test]
fn capped_output_starts_at_a_character() {
    // The cut falls inside a 4-byte character: its 3 remaining bytes are dropped too.
    let mut b = CappedBuffer::default();
    b.push("😀".as_bytes());
    b.push(&vec![b'a'; OUTPUT_CAP - 3]);
    let s = b.into_string();
    assert!(
        s.starts_with("[oughta: 4 earlier bytes dropped]\naaa"),
        "{}",
        &s[..40]
    );
    assert!(!s.contains('\u{FFFD}'));
    // A character has at most 3 bytes after its first: more were never UTF-8, and stay.
    let mut b = CappedBuffer::default();
    b.push(&[b'a', 0x80, 0x80, 0x80, 0x80, 0x80]);
    b.push(&vec![b'a'; OUTPUT_CAP - 5]);
    let s = b.into_string();
    let start = "[oughta: 4 earlier bytes dropped]\n\u{FFFD}\u{FFFD}a";
    assert!(s.starts_with(start), "{}", &s[..40]);
}
