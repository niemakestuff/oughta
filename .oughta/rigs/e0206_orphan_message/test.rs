use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;

#[test]
fn e0206_orphan_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    let text = run_text(p);
    assert!(
        text.contains("E0206: two is an ORPHAN: it has a lock entry or rig folder but isn't a concrete ought. Run: oughta lock"),
        "{text}"
    );
}
