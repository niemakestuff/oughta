use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0301_not_utf8() {
    assert_eq!(
        status_error(&[("oughts/a.yaml", b"intent: x\nchecked: caf\xe9\n")]),
        "E0301: oughts/a.yaml:2: not UTF-8 text; save the file as UTF-8"
    );
    // A file saved as UTF-16, as some Windows editors do.
    let utf16: Vec<u8> = [0xfeff_u16]
        .into_iter()
        .chain("intent: x\nchecked: always\n".encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(
        status_error(&[("oughts/a.yaml", &utf16)]),
        "E0301: oughts/a.yaml:1: not UTF-8 text; save the file as UTF-8"
    );
}
