use crate::common;
use common::{status_json, write};

#[test]
fn spec_reads_ignored_files() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".gitignore", "oughts/hidden.yaml\n");
    write(p, "oughts/.gitignore", "*.yaml\n");
    write(p, "oughts/hidden.yaml", "intent: x\nchecked: always\n");
    write(p, "oughts/shown.yaml", "intent: y\nchecked: always\n");
    let s = status_json(p);
    assert_eq!(s["hidden"]["drift"], "MISSING", "{s:?}");
    assert_eq!(s["shown"]["drift"], "MISSING", "{s:?}");
}
