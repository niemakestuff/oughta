use crate::common;
use crate::helpers::drift_behaviors::*;
use crate::helpers::drill::*;
use common::{PASSING_RIG, drift_of, lock};

#[test]
fn e0701_lock_refused_while_runs_hold_the_project_lock() {
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock_shared().unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
    drop(held);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "x"), "OK");
    // While another `oughta lock` holds it, what's on disk isn't what that one will leave: read
    // before taking the project lock, it would be written back over that one's lock.
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock().unwrap();
    std::fs::write(
        p.join(".oughta/oughta.lock"),
        "format_version: 2\nextra: 1\n",
    )
    .unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
}

#[test]
fn lock_refuses_while_runs_are_in_progress() {
    let dir = project_with(&crate::helpers::drill::drill_rig(
        "[(3, Verdict.Pass), (42, Verdict.Fail)]",
    ));
    let p = dir.path();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock_shared().unwrap();
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 2);
    assert!(out.contains("E0701"), "{out}");
    drop(held);
    assert_eq!(lock(p, &["x"]).0, 0);
}
