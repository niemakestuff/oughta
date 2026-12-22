use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn status_depth_with_drift() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/deep/x.yaml",
        "intent: d\nthree:\n  intent: Third.\n  checked: always\n",
    );
    let (code, text, _) = run(p, &["status", "--drift", "MISSING", "--depth", "1"]);
    assert_eq!(code, 0);
    let shown: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(shown, ["deep"], "{text}");
}
