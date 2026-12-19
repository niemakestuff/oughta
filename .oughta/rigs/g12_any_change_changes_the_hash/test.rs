use crate::common;
use crate::helpers::drift::*;
use common::{PASSING_RIG, drift_of, lock, write};
use std::path::Path;

#[test]
fn g12_any_change_changes_the_hash() {
    let dir = locked_project();
    let p = dir.path();
    let check = |p: &Path, expect: &str| {
        assert_eq!(drift_of(p, "one"), expect);
    };
    // Edit.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    check(p, "MODIFIED");
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    check(p, "OK");
    // CRLF hashes the same as LF.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &PASSING_RIG.replace('\n', "\r\n"),
    );
    check(p, "OK");
    // Add, rename, delete a helper.
    write(p, ".oughta/rigs/one/lib/h.star", "X = 1\n");
    check(p, "MODIFIED");
    lock(p, &["one"]);
    check(p, "OK");
    std::fs::rename(
        p.join(".oughta/rigs/one/lib/h.star"),
        p.join(".oughta/rigs/one/lib/g.star"),
    )
    .unwrap();
    check(p, "MODIFIED");
    std::fs::remove_file(p.join(".oughta/rigs/one/lib/g.star")).unwrap();
    check(p, "MODIFIED");
    lock(p, &["one"]);
    // shared/ is in every rig.
    write(p, ".oughta/shared/x.star", "Y = 2\n");
    check(p, "MODIFIED");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
    let (_, out) = lock(p, &[]);
    assert!(
        out.contains("Rig changed, intent unchanged: one, two"),
        "{out}"
    );
    // Ignored files and state never count.
    write(p, ".oughta/rigs/one/.gitignore", "scratch/\n");
    lock(p, &["one"]);
    write(p, ".oughta/rigs/one/scratch/tmp.txt", "x");
    write(p, ".oughta/rigs/one/state/last.json", "{}");
    write(p, ".oughta/shared/scratch.txt", "x");
    write(p, ".gitignore", ".oughta/shared/scratch.txt\n");
    check(p, "OK");
}

#[test]
fn g12_loaded_rig_and_shared_changes_change_the_hash() {
    // one loads a function from two's rig.
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/two/rig.star",
        &format!("def helper() -> int:\n    return 1\n\n{PASSING_RIG}"),
    );
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("load(\"rig:two\", \"helper\")\n\n{PASSING_RIG}"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    let changed = |p: &Path, what: &str| {
        assert_eq!(drift_of(p, "one"), "MODIFIED", "{what}");
        assert_eq!(lock(p, &[]).0, 0, "{what}");
        assert_eq!(drift_of(p, "one"), "OK", "{what}");
    };
    // In the loaded rig's folder: edit, add, rename, delete.
    let two = ".oughta/rigs/two";
    write(
        p,
        &format!("{two}/rig.star"),
        &format!("def helper() -> int:\n    return 2\n\n{PASSING_RIG}"),
    );
    changed(p, "edit in a loaded rig");
    write(p, &format!("{two}/data.txt"), "a\n");
    changed(p, "add in a loaded rig");
    std::fs::rename(p.join(two).join("data.txt"), p.join(two).join("moved.txt")).unwrap();
    changed(p, "rename in a loaded rig");
    std::fs::remove_file(p.join(two).join("moved.txt")).unwrap();
    changed(p, "delete in a loaded rig");
    // In shared/: add, edit, rename, delete.
    write(p, ".oughta/shared/s.star", "S = 1\n");
    changed(p, "add in shared");
    write(p, ".oughta/shared/s.star", "S = 2\n");
    changed(p, "edit in shared");
    std::fs::rename(
        p.join(".oughta/shared/s.star"),
        p.join(".oughta/shared/t.star"),
    )
    .unwrap();
    changed(p, "rename in shared");
    std::fs::remove_file(p.join(".oughta/shared/t.star")).unwrap();
    changed(p, "delete in shared");
}
