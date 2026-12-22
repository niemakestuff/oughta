use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::status_json;

#[test]
fn status_json_prose_normalized() {
    let dir = locked_project();
    let p = dir.path();
    let s = status_json(p);
    assert_eq!(s["one"]["intent"], "First thing, spread out.");
    assert_eq!(s["one"]["checked"], "always");
    let (_, text, _) = run(p, &["status", "one", "-v"]);
    assert!(text.contains("intent: First thing, spread out."), "{text}");
    assert!(text.contains("checked: always"), "{text}");
}
