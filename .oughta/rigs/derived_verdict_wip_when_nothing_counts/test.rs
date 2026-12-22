use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{status_json, write};

#[test]
fn derived_verdict_wip_when_nothing_counts() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n  wip: true\n",
    );
    let s = status_json(p);
    assert_eq!(s["top"]["verdict"], "WIP");
    let line = status_line(p, &[], "top");
    assert!(line.starts_with("- WIP"), "{line}");
}
