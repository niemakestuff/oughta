use crate::common;
use common::{drift_of, write};

#[test]
fn spec_wip_false_cant_undo_an_ancestor() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: x\nwip: true\nb:\n  intent: y\n  wip: false\n  c:\n    intent: z\n    checked: always\n    wip: false\n";
    write(p, "oughts/a.yaml", spec);
    assert_eq!(drift_of(p, "c"), "WIP");
    write(p, "oughts/a.yaml", &spec.replace("wip: true\n", ""));
    assert_eq!(drift_of(p, "c"), "MISSING");
}
