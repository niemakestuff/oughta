use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn e0306_wording() {
    let tail = "has a `checked` and children. An ought with `checked` is concrete and has no children; remove `checked` to make it abstract, or move the children";
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nchecked: always\nb:\n  intent: y\n  checked: always\n"
        )]),
        format!("E0306: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  checked: always\n  c:\n    intent: z\n    checked: always\n"
        )]),
        format!("E0306: oughts/a.yaml:2: ought `b` {tail}")
    );
}
