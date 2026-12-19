use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn e0306_wording() {
    let tail = "has a `when` and children. An ought with `when` is concrete and has no children; remove `when` to make it abstract, or move the children";
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nwhen: always\nb:\n  intent: y\n  when: always\n"
        )]),
        format!("E0306: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  when: always\n  c:\n    intent: z\n    when: always\n"
        )]),
        format!("E0306: oughts/a.yaml:2: ought `b` {tail}")
    );
}
