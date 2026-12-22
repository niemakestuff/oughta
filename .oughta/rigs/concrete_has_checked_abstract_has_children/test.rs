use crate::helpers::spec_tree::*;

#[test]
fn concrete_has_checked_abstract_has_children() {
    let err = rejected(
        &[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  checked: always\n  c:\n    intent: z\n    checked: always\n",
        )],
        "E0306",
    );
    assert!(
        err.contains("oughts/a.yaml:2") && err.contains("`b`"),
        "{err}"
    );
    let err = rejected(
        &[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  checked: always\nchild_1:\n  intent: z\n",
        )],
        "E0308",
    );
    assert!(
        err.contains("oughts/a.yaml:5") && err.contains("`child_1`"),
        "{err}"
    );
    rejected(&[("oughts/a.yaml", "intent: x\n")], "E0308");
    rejected(&[("oughts/a.yaml", "intent: x\nwip: false\n")], "E0308");
    accepted(&[("oughts/a.yaml", "intent: x\nwip: true\n")]);
    accepted(&[("oughts/a.yaml", "intent: x\nwip: true\nb:\n  intent: y\n")]);
    accepted(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  c:\n    intent: z\n    checked: always\n",
    )]);
}
