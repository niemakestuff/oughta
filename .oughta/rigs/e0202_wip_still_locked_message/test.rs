use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, write};

#[test]
fn e0202_wip_still_locked_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing.\n  wip: true"),
    );
    let text = run_text(p);
    assert!(
        text.contains(
            "E0202: one is WIP but still locked, so it counts as not passing. Run: oughta lock one"
        ),
        "{text}"
    );
    assert_eq!(lock(p, &["one"]).0, 0);
    let text = run_text(p);
    assert!(!text.contains("E0202"), "{text}");
    assert!(run_rows(p, &["one"])["one"].get("code").is_none());
}
