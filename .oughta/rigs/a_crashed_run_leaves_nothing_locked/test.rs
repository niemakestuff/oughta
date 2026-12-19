use crate::common;
use crate::helpers::state::*;
use common::{json, lock};
use serde_json::Value;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn a_crashed_run_leaves_nothing_locked() {
    let rig = format!(
        "def probe(ctx: ProbeContext, OUGHTA_SLEEP: str = \"\") -> Verdict:\n    if OUGHTA_SLEEP:\n        ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 120000)\n",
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
    let lock_file = p.join(".oughta/rigs/x/state/.lock");
    let started = Instant::now();
    while !lock_file.exists() {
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
    // The OS released both locks.
    let (code, v) = json(p, &["run"]);
    assert_eq!(
        (code, &v["oughts"][0]["result"]),
        (0, &Value::from("read")),
        "{v}"
    );
    assert_eq!(lock(p, &[]).0, 0);
}
