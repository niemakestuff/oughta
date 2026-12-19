use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, lock, status_json, write};

#[test]
fn ignored_link_skipped() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/one/.gitignore", "linked\n");
    std::fs::create_dir_all(p.join("elsewhere")).unwrap();
    write(p, "elsewhere/data.txt", "outside\n");
    assert_eq!(lock(p, &[]).0, 0);
    if !link_dir(&p.join("elsewhere"), &p.join(".oughta/rigs/one/linked")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    // Neither BROKEN nor MODIFIED: the link isn't in the hashed set.
    assert_eq!(status_json(p)["one"]["drift"], "OK");
    write(p, "elsewhere/data.txt", "changed\n");
    assert_eq!(status_json(p)["one"]["drift"], "OK");
}
