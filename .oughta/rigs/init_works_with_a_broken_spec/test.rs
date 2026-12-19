use crate::common;
use common::{oughta, output, write};

#[test]
fn init_works_with_a_broken_spec() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: [\n");
    oughta(p).arg("status").assert().code(2);
    let (code, out, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("the oughta section"), "{out}");
    assert!(!out.contains("Existing tests or docs?"), "{out}");
}
