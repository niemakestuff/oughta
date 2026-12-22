use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn entries_in_byte_order() {
    let dir = common::project();
    let p = dir.path();
    for file in ["ab.yaml", "a_c.yaml", "a1.yaml", "a.yaml", "a_b/x.yaml"] {
        write(p, &format!("oughts/{file}"), "intent: x\nchecked: always\n");
    }
    assert_eq!(names(p), ["a", "a1", "a_b", "x", "a_c", "ab"]);
}
