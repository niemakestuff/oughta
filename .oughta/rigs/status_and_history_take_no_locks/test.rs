use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::oughta;
use std::time::Duration;

#[test]
fn status_and_history_take_no_locks() {
    let dir = locked(&[("x", "always", &probe_rig("", "    return Verdict.Pass"))]);
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // Hold the project lock as oughta lock does, and x's ought lock as a run reading it does.
    let run_lock = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    run_lock.lock().unwrap();
    let ought_lock = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.lock"))
        .unwrap();
    ought_lock.lock().unwrap();
    let held = oughta(p).arg("lock").output().unwrap();
    assert!(
        String::from_utf8_lossy(&held.stderr).starts_with("E0701"),
        "the project lock is held"
    );
    for args in [
        &["status"][..],
        &["status", "--format", "json"],
        &["status", "x", "-v"],
        &["history"],
        &["history", "--format", "json"],
        &["history", "--stats"],
    ] {
        let out = oughta(p)
            .args(args)
            .timeout(Duration::from_secs(30))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?} waited or failed");
        assert!(!out.stdout.is_empty(), "{args:?}");
    }
    drop((run_lock, ought_lock));
}
