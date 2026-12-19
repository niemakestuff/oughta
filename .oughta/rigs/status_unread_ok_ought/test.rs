use crate::helpers::drift_behaviors::*;

#[test]
fn status_unread_ok_ought() {
    let dir = locked_project();
    let p = dir.path();
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("· OK"), "{line}");
    assert!(line.ends_with(" one  not read yet"), "{line}");
}
