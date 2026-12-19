use crate::helpers::spec_lock_and_status::*;

#[test]
fn dangling_lock_link_refused() {
    // Read as no lock, every ought would be MISSING and lock would write over the link.
    let dir = locked_project();
    let p = dir.path();
    let lock_file = p.join(".oughta").join("oughta.lock");
    std::fs::remove_file(&lock_file).unwrap();
    // A file symlink where the system allows one (on Windows it needs developer mode).
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(p.join("gone.lock"), &lock_file).is_err() {
        link_to(&p.join("gone"), &lock_file);
    }
    #[cfg(unix)]
    link_to(&p.join("gone.lock"), &lock_file);
    for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(err.starts_with("E0104: "), "{args:?}: {err}");
        let (path, _) = err[7..].rsplit_once(": ").unwrap();
        assert!(
            path.replace('\\', "/").ends_with("/.oughta/oughta.lock"),
            "{err}"
        );
    }
    assert!(lock_file.symlink_metadata().is_ok() && !lock_file.exists());
}
