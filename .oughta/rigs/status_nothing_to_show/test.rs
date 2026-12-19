use crate::helpers::drift_behaviors::*;

#[test]
fn status_nothing_to_show() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out, _) = cmd(p, &["status", "--drift", "BROKEN"]);
    assert_eq!(code, 0);
    assert_eq!(out, "nothing to show\n");
}
