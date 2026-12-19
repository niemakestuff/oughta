use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn e0308_wording() {
    let tail = "has no `when` and no children. Add `when` to make it concrete, or add child oughts";
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n")]),
        format!("E0308: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n\nb:\n  intent: y\n")]),
        format!("E0308: oughts/a.yaml:3: ought `b` {tail}")
    );
}
