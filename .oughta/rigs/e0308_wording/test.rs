use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn e0308_wording() {
    let tail = "has no `checked` and no children. Add `checked` to make it concrete, add child oughts, \
                or mark it `wip: true` while it's being planned";
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n")]),
        format!("E0308: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n\nb:\n  intent: y\n")]),
        format!("E0308: oughts/a.yaml:3: ought `b` {tail}")
    );
}
