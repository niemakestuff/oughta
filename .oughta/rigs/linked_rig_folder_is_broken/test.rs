use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, status_json, write};

#[test]
fn linked_rig_folder_is_broken() {
    let reason =
        "is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file";
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, "elsewhere/rig/rig.star", PASSING_RIG);
    if !link_dir(&p.join("elsewhere/rig"), &p.join(".oughta/rigs/one")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    assert_eq!(status_json(p)["one"]["drift"], "BROKEN");
    let line = status_line(p, "one");
    assert!(
        line.ends_with(&format!("  .oughta/rigs/one {reason}")),
        "{line}"
    );
    // The same for .oughta/shared/ itself.
    unlink_dir(&p.join(".oughta/rigs/one"));
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(status_json(p)["one"]["drift"], "MISSING");
    std::fs::create_dir_all(p.join("elsewhere/shared")).unwrap();
    let _ = std::fs::remove_dir_all(p.join(".oughta/shared"));
    assert!(link_dir(
        &p.join("elsewhere/shared"),
        &p.join(".oughta/shared")
    ));
    let line = status_line(p, "one");
    assert!(
        line.ends_with(&format!("  .oughta/shared {reason}")),
        "{line}"
    );
}
