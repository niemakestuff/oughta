use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, lock, status_json, write};

#[test]
fn drift_reading_counts_once_locked() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let (code, out, err) = run(p, &["run", "one", "--drift", "MISSING"]);
    assert_eq!(code, 1, "{out}{err}");
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert!(s["one"]["verdict"].is_null(), "{s:?}");
    assert_eq!(s["top"]["verdict"], "UNKNOWN");
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "OK");
    assert_eq!(s["one"]["verdict"], "PASS");
    assert_eq!(s["top"]["verdict"], "PASS");
    // Read again, then the rig changes before the lock: that reading doesn't count.
    let (code, _, _) = run(p, &["run", "one"]);
    assert_eq!(code, 0);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out, err) = run(p, &["run", "one", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(status_json(p)["one"]["verdict"].is_null());
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited again\n"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "OK");
    assert!(s["one"]["verdict"].is_null(), "{s:?}");
}
