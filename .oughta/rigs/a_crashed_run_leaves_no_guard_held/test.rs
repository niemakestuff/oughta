use crate::common;
use crate::helpers::state::*;
use common::{json, lock};
use serde_json::Value;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn a_crashed_run_leaves_no_guard_held() {
    let rig = format!(
        "def probe(ctx: ProbeContext, OUGHTA_SLEEP: str = \"\") -> Verdict:\n    if OUGHTA_SLEEP:\n        ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 120000)\n",
        sleep_cmd("OUGHTA_SLEEP")
    );
    let dir = one("always", &rig);
    let p = dir.path();
    let mut child = std::process::Command::new(common::bin())
        .arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("OUGHTA_SLEEP", "60")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let guard_file = p.join(".oughta/rigs/x/state/.guard");
    let started = Instant::now();
    while !guard_file.exists() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the run never started"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(1000));
    // The run is busy with x: another run sees it.
    let (_, v) = json(p, &["run"]);
    assert_eq!(v["oughts"][0]["result"], "busy", "{v}");
    child.kill().unwrap();
    child.wait().unwrap();
    // The OS released both guards.
    let (code, v) = json(p, &["run"]);
    assert_eq!(
        (code, &v["oughts"][0]["result"]),
        (0, &Value::from("read")),
        "{v}"
    );
    assert_eq!(lock(p, &[]).0, 0);
}

#[test]
fn a_killed_lock_leaves_no_guard_held() {
    use crate::helpers::drift_behaviors::{drill_command_rig, project_x};
    let dir = project_x(&drill_command_rig(&sleep_cmd("\"60\"")));
    let p = dir.path();
    let mut child = std::process::Command::new(common::bin())
        .arg("lock")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let guard_file = p.join(".oughta/run.guard");
    let started = Instant::now();
    while !guard_file.exists() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the lock never started"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(1000));
    // The lock holds the run guard while it drills x.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("runs in progress"), "{out}");
    child.kill().unwrap();
    child.wait().unwrap();
    // The OS released the run guard: lock locks and run reads.
    common::write(p, ".oughta/rigs/x/rig.star", common::PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let (_, v) = json(p, &["run"]);
    assert_eq!(v["oughts"][0]["result"], "read", "{v}");
}
