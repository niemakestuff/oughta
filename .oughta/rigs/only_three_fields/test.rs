use crate::helpers::spec::*;

#[test]
fn typo_in_a_field_is_an_error_with_file_and_line() {
    let err = status_error(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  wehn: always\n",
    )]);
    assert!(
        err.starts_with("E0303: oughts/a.yaml:4: `wehn` is not a field"),
        "{err}"
    );
}

#[test]
fn every_spec_rule_has_its_error() {
    let cases: &[(&str, &str, &str)] = &[
        ("oughts/a.yml", "intent: x\n", "E0302"),
        ("oughts/a.yaml", "when: always\n", "E0304"),
        ("oughts/a.yaml", "intent: ''\nwhen: always\n", "E0304"),
        ("oughts/a.yaml", "intent: x\nwhen: 5\n", "E0305"),
        ("oughts/a.yaml", "intent: x\nwhen: Always\n", "E0305"),
        (
            "oughts/a.yaml",
            "intent: x\nwhen: always\nb:\n  intent: y\n  when: always\n",
            "E0306",
        ),
        (
            "oughts/a.yaml",
            "intent: x\nwhen: always\nwip: yes\n",
            "E0307",
        ),
        ("oughts/a.yaml", "intent: x\n", "E0308"),
        (
            "oughts/a.yaml",
            "intent: x\nchild_1:\n  intent: y\n",
            "E0308",
        ),
        ("oughts/a.yaml", "# nothing\n", "E0309"),
        ("oughts/A.yaml", "intent: x\nwhen: always\n", "E0310"),
        (
            "oughts/a.yaml",
            "intent: x\nBad-Name:\n  intent: y\n  when: always\n",
            "E0310",
        ),
        ("oughts/con.yaml", "intent: x\nwhen: always\n", "E0311"),
        (
            "oughts/a.yaml",
            "intent: x\nlpt3:\n  intent: y\n  when: always\n",
            "E0311",
        ),
        ("oughts/intent.yaml", "intent: x\nwhen: always\n", "E0311"),
        ("oughts/a.yaml", "- x\n", "E0313"),
        ("oughts/a.yaml", "intent: [x\n", "E0301"),
    ];
    for (path, text, code) in cases {
        let err = status_error(&[(path, text)]);
        assert!(
            err.starts_with(code),
            "{path} {text:?}: expected {code}, got {err}"
        );
    }
}
