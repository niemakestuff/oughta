use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::oughta;
use std::time::Duration;

#[test]
fn status_and_history_take_no_guards() {
    let dir = locked(&[("x", "always", &probe_rig("", "    return Verdict.Pass"))]);
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // Hold the run guard as oughta lock does, and x's ought guard as a run reading it does.
    let run_guard = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/run.guard"))
        .unwrap();
    run_guard.lock().unwrap();
    let ought_guard = std::fs::File::options()
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.guard"))
        .unwrap();
    ought_guard.lock().unwrap();
    let held = oughta(p).arg("lock").output().unwrap();
    assert!(
        String::from_utf8_lossy(&held.stderr).starts_with("E0701"),
        "the run guard is held"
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
    drop((run_guard, ought_guard));
}
