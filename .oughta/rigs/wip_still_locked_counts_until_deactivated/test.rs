use crate::common;
use crate::helpers::drift_states::*;
use common::{drift_of, lock, oughta, read, status_json, write};

#[test]
fn wip_with_a_lock_entry_until_lock_deactivates_it() {
    let dir = crate::helpers::drift::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "WIP");
    let human = oughta(p).arg("status").output().unwrap();
    assert!(String::from_utf8_lossy(&human.stdout).contains("still locked: run oughta lock"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated") && out.contains("one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("one:"));
    assert!(p.join(".oughta/rigs/one/rig.star").exists(), "rig kept");
    // Removing wip: MISSING until locked again.
    write(p, "oughts/top.yaml", crate::helpers::drift::SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
}

#[test]
fn wip_still_locked_counts_until_deactivated() {
    let dir = crate::helpers::drift_states::locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift_states::SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    // Still locked: not read, and it counts as not passing.
    let (code, rows) = run(p, &[]);
    assert_eq!(code, 1);
    assert_eq!(rows["one"]["drift"], "WIP");
    assert_eq!(rows["one"]["code"], "E0202");
    assert_eq!(readings(p, "one"), 1);
    // `oughta lock` removes the entry and tells the human it's deactivated.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated (marked WIP, no longer checked):\n    one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("  one:"));
    assert_eq!(run(p, &[]).0, 0, "no longer counts");
    // Rig and state are kept; removing wip makes it MISSING until locked again.
    assert!(p.join(".oughta/rigs/one/rig.star").is_file());
    assert_eq!(readings(p, "one"), 1);
    write(p, "oughts/top.yaml", crate::helpers::drift_states::SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "one"), "OK");
}
