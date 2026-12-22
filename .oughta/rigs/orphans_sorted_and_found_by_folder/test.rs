use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, status_json, write};
use serde_json::json;

#[test]
fn orphans_sorted_and_found_by_folder() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/zeta/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/alpha/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/top/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/notes.txt", "not a rig folder\n");
    // `two` is an orphan by its lock entry alone.
    std::fs::remove_dir_all(p.join(".oughta/rigs/two")).unwrap();
    assert_eq!(
        status_json(p)["<orphans>"],
        json!(["alpha", "top", "two", "zeta"])
    );
}
