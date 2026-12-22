use crate::helpers::drift_behaviors::*;

#[test]
fn broken_reason_for_a_symlink() {
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/one/rig.star");
    let link = p.join(".oughta/rigs/one/link.star");
    // Symlinks need Developer Mode or admin rights on Windows: without them this test checks
    // nothing, so it says it skipped and the ought reads UNKNOWN rather than PASS or FAIL.
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link);
    if let Err(e) = made {
        eprintln!("can't make a symlink here ({e}); skipped");
        return;
    }
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with("  .oughta/rigs/one/link.star is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file"),
        "{line}"
    );
}
