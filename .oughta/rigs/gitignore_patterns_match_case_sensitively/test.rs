use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, lock, status_json, write};

#[test]
fn gitignore_patterns_match_case_sensitively() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/one/.gitignore",
        "notes.txt
",
    );
    write(
        p,
        ".oughta/rigs/one/sub/notes.txt",
        "ignored
",
    );
    write(
        p,
        ".oughta/rigs/one/Notes.txt",
        "hashed
",
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        ".oughta/rigs/one/sub/notes.txt",
        "still ignored
",
    );
    assert_eq!(status_json(p)["one"]["drift"], "OK");
    // Even where the file system ignores case, `notes.txt` doesn't match `Notes.txt`.
    write(
        p,
        ".oughta/rigs/one/Notes.txt",
        "changed
",
    );
    assert_eq!(status_json(p)["one"]["drift"], "MODIFIED");
}
