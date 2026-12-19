use super::unit_helpers::*;

#[test]
fn output_decoded_lossily() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("bad.bin"), b"\xffok").unwrap();
    let (out, err): (&[&str], &[&str]) = if cfg!(windows) {
        (
            &["cmd", "/c", "type bad.bin"],
            &["cmd", "/c", "type bad.bin 1>&2"],
        )
    } else {
        (&["cat", "bad.bin"], &["sh", "-c", "cat bad.bin >&2"])
    };
    let o = run_in(dir.path(), out, None, 10000).unwrap();
    assert_eq!(o.standard_output, "\u{FFFD}ok");
    let e = run_in(dir.path(), err, None, 10000).unwrap();
    assert_eq!(e.standard_error, "\u{FFFD}ok");
}
