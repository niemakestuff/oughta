use crate::common;
use crate::helpers::workflow::*;
use common::lock;

#[test]
fn lock_summary_nothing_changed() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("\nNo requirement changes.\n"), "{out}");
    assert!(!out.contains("relay"), "{out}");
}
