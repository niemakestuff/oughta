use crate::helpers::drift_behaviors::*;
use std::time::Duration;

#[test]
fn status_and_history_change_no_files() {
    let dir = locked_project();
    let p = dir.path();
    assert_eq!(cmd(p, &["run"]).0, 0);
    std::fs::remove_file(p.join(".oughta/run.guard")).unwrap();
    let before = snapshot(p);
    std::thread::sleep(Duration::from_millis(50));
    for args in [
        &["status"][..],
        &["status", "-v"],
        &["status", "--format", "json"],
        &["history"],
        &["history", "--stats"],
        &["history", "--format", "json"],
    ] {
        assert_eq!(cmd(p, args).0, 0, "{args:?}");
    }
    assert!(snapshot(p) == before, "a file changed");
    assert!(!p.join(".oughta/run.guard").exists());
}
