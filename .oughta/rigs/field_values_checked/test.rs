use crate::common;
use crate::helpers::spec_tree::*;
use common::{status_json, write};

#[test]
fn field_values_checked() {
    for (text, code) in [
        ("checked: always\n", "E0304"),
        ("intent: ''\nchecked: always\n", "E0304"),
        ("intent: '  '\nchecked: always\n", "E0304"),
        ("intent: 5\nchecked: always\n", "E0304"),
        ("intent: [x]\nchecked: always\n", "E0304"),
        ("intent: x\nchecked: ''\n", "E0305"),
        ("intent: x\nchecked: 5\n", "E0305"),
        ("intent: x\nchecked: true\n", "E0305"),
        ("intent: x\nchecked: always\nwip: yes\n", "E0307"),
        ("intent: x\nchecked: always\nwip: 'true'\n", "E0307"),
        ("intent: x\nchecked: always\nwip: 1\n", "E0307"),
        ("", "E0309"),
        ("# only a comment\n", "E0309"),
    ] {
        rejected(&[("oughts/a.yaml", text)], code);
    }
    for spelling in ["Always", "ALWAYS"] {
        let err = rejected(
            &[(
                "oughts/a.yaml",
                &format!("intent: x\nchecked: {spelling}\n"),
            )],
            "E0305",
        );
        assert!(err.contains("write `always` exactly"), "{err}");
    }
    // `always` is compared after normalization.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nchecked: >\n  always\n\nwip: false\n",
    );
    let s = status_json(p);
    assert_eq!(s["a"]["checked"], "always");
    assert_eq!(s["a"]["needs"], serde_json::json!(["probe"]));
}
