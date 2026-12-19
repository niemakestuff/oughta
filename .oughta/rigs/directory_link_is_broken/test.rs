use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::status_json;

#[test]
fn directory_link_is_broken() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    std::fs::create_dir_all(p.join("elsewhere")).unwrap();
    if !link_dir(&p.join("elsewhere"), &p.join(".oughta/rigs/one/linked")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    assert_eq!(status_json(p)["one"]["drift"], "BROKEN");
    assert!(
        status_line(p, "one").ends_with("  .oughta/rigs/one/linked is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file"),
        "{}",
        status_line(p, "one")
    );
}
