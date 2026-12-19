use crate::common;
use crate::helpers::drift::*;
use common::{PASSING_RIG, drift_of, lock, write};

#[test]
fn g11_symlink_in_the_hashed_set_is_broken() {
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/one/rig.star");
    let link = p.join(".oughta/rigs/one/link.star");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link).is_ok();
    // A file symlink needs Developer Mode or admin rights on Windows.
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link).is_ok();
    if made {
        assert_eq!(drift_of(p, "one"), "BROKEN", "file link");
        std::fs::remove_file(&link).unwrap();
        assert_eq!(drift_of(p, "one"), "OK");
    }
    // A directory link (a junction on Windows) needs no extra rights anywhere.
    let elsewhere = tempfile::tempdir().unwrap();
    write(elsewhere.path(), "h.star", "H = 1\n");
    let link = p.join(".oughta").join("rigs").join("two").join("lib");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(elsewhere.path(), &link).is_ok();
    // cmd reads a `/` in a path as a switch.
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.to_string_lossy().replace('/', "\\"))
        .arg(elsewhere.path().to_string_lossy().replace('/', "\\"))
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(made, "couldn't make a directory link");
    assert_eq!(drift_of(p, "two"), "BROKEN", "directory link");
}

#[test]
fn g11_load_outside_the_hashed_set_is_broken() {
    let elsewhere = tempfile::tempdir().unwrap();
    let outside = write(elsewhere.path(), "x.star", "X = 1\n");
    let absolute = outside.to_string_lossy().replace('\\', "/");
    for (path, why) in [
        ("secret.star", "a git-ignored file"),
        ("../x.star", "a path with .."),
        (absolute.as_str(), "an absolute path"),
    ] {
        let dir = locked_project();
        let p = dir.path();
        write(p, ".oughta/rigs/one/secret.star", "X = 1\n");
        write(p, ".oughta/rigs/one/.gitignore", "secret.star\n");
        write(p, ".oughta/rigs/x.star", "X = 1\n");
        lock(p, &["one"]);
        assert_eq!(drift_of(p, "one"), "OK", "{why}");
        write(
            p,
            ".oughta/rigs/one/rig.star",
            &format!("load(\"{path}\", \"X\")\n{PASSING_RIG}"),
        );
        assert_eq!(drift_of(p, "one"), "BROKEN", "{why}");
    }
}
