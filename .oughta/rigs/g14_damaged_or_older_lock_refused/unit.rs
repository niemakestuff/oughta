use super::*;

#[test]
fn g14_older_lock_read_only_by_lock() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "oughts/t.yaml",
        "intent: t\na:\n  intent: A.\n  checked: always\n",
    );
    let project = || Project {
        root: root.to_path_buf(),
    };
    let older = crate::lock::VERSION - 1;
    // Fields an older lock may have and this version doesn't know aren't read at all.
    write(
        ".oughta/oughta.lock",
        &format!("version: {older}\noughts:\n  a:\n    an_old_field: x\n"),
    );
    assert!(matches!(
        Workspace::load(project()),
        Err(Error::LockOlder { found, supported: crate::lock::VERSION }) if found == u64::from(older)
    ));
    let (ws, found) = Workspace::load_for_lock(project()).unwrap();
    assert_eq!(found, Some(u64::from(older)));
    assert!(ws.lock.oughts.is_empty());
    // A current lock is read as it is, by `oughta lock` too.
    write(
        ".oughta/oughta.lock",
        &crate::lock::Lock::default().render(),
    );
    let (_, found) = Workspace::load_for_lock(project()).unwrap();
    assert_eq!(found, None);
}
