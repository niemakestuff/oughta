use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, sleep_cmd, write};
use std::time::{Duration, Instant};

#[test]
fn e0703_lock_interrupted_writes_nothing() {
    let dir = project_x(&drill_command_rig(&sleep_cmd(30)));
    let p = dir.path();
    // An orphan rig folder, which a finished lock would remove.
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let started = Instant::now();
    let Some((code, err)) = interrupted_lock(p) else {
        eprintln!("no console to send Ctrl-Break to; skipped");
        return;
    };
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "waited for the drill"
    );
    assert_eq!(code, 130, "{err}");
    assert!(
        err.contains("E0703: interrupted; nothing from this run was written"),
        "{err}"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
    assert!(p.join(".oughta/rigs/gone/rig.star").exists(), "removed");
}
