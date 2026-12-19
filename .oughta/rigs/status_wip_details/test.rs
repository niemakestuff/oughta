use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, write};

#[test]
fn status_wip_details() {
    let dir = locked_project();
    let p = dir.path();
    let flagged_self = spec_with("First thing.", "First thing.\n  wip: true");
    let flagged_top = spec_with("intent: Top.", "intent: Top.\nwip: true");
    write(p, "oughts/top.yaml", &flagged_top);
    assert!(
        status_line(p, &[], "one").ends_with("  (via top; still locked: run oughta lock)"),
        "{}",
        status_line(p, &[], "one")
    );
    write(p, "oughts/top.yaml", &flagged_self);
    assert!(status_line(p, &[], "one").ends_with("  (still locked: run oughta lock)"));
    assert_eq!(lock(p, &["one"]).0, 0);
    let line = status_line(p, &[], "one");
    assert!(
        line.starts_with("- WIP") && line.ends_with(" one"),
        "{line}"
    );
    write(p, "oughts/top.yaml", &flagged_top);
    assert_eq!(lock(p, &[]).0, 0);
    assert!(status_line(p, &[], "one").ends_with("  (via top)"));
}
