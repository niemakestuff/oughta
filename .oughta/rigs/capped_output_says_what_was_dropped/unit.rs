use super::*;

#[test]
fn capped_buffer_keeps_the_last_mib() {
    assert_eq!(OUTPUT_CAP, 1024 * 1024);
    let mut b = CappedBuffer::default();
    b.push(&vec![b'a'; OUTPUT_CAP]);
    b.push(b"tail");
    let s = b.into_string();
    assert!(s.starts_with("[oughta: 4 earlier bytes dropped]\n"));
    assert!(s.ends_with("tail"));
    assert_eq!(
        s.len(),
        OUTPUT_CAP + "[oughta: 4 earlier bytes dropped]\n".len()
    );
}
