use super::*;

#[test]
fn failed_rename_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    // A non-empty folder can't be replaced by a file, on any system.
    let target = dir.path().join("last.json");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("inside"), "x").unwrap();
    let err = write_atomic(&target, b"new").unwrap_err();
    // It names FILE, not FILE.tmp: FILE is what stays as it was.
    let message = err.to_string();
    assert!(
        message.starts_with(&format!("E0104: {}: ", target.display())),
        "{message}"
    );
    assert!(!message.contains("last.json.tmp"), "{message}");
    assert!(target.join("inside").exists(), "the target stays as it was");
    assert!(
        !dir.path().join("last.json.tmp").exists(),
        "no temporary file left"
    );
}

#[test]
fn rename_waits_for_a_briefly_held_file() {
    // Held the way an editor or a virus scanner may hold it. On Windows that's shared for
    // reading and writing, not for deleting, which a rename over it needs; elsewhere a
    // rename over an open file always works.
    fn hold(path: &std::path::Path) -> std::fs::File {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 1 | 2);
        options.open(path).unwrap()
    }
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("last.json");
    std::fs::write(&target, "old").unwrap();
    let held = hold(&target);
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        drop(held);
    });
    write_atomic(&target, b"new").unwrap();
    release.join().unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");

    // Held for longer than the retries last: on Windows it fails as any failed rename does.
    let held = hold(&target);
    let start = std::time::Instant::now();
    let result = write_atomic(&target, b"newer");
    let took = start.elapsed();
    drop(held);
    if cfg!(windows) {
        // About a second of retries: not a few tries, not a long wait.
        assert!(
            (800..3000).contains(&took.as_millis()),
            "gave up after {took:?}"
        );
        let err = result.unwrap_err();
        assert!(err.to_string().starts_with("E0104: "), "{err}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
    } else {
        result.unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "newer");
    }
    assert!(!dir.path().join("last.json.tmp").exists());
}
