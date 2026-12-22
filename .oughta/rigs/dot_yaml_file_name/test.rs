use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn dot_yaml_file_name() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/.yaml", "intent: x\nchecked: always\n");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2);
    assert_eq!(
        err.trim_end(),
        "E0310: oughts/.yaml: `` is not a valid ought name. Names are lowercase letters, digits and `_`"
    );
}
