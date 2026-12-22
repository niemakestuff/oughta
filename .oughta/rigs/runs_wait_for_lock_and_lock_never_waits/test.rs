use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, human, lock};
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn runs_wait_for_lock_and_lock_never_waits() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let run_guard = p.join(".oughta/run.guard");
    // While `oughta lock` holds the run guard, run and drill wait for it.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&run_guard)
        .unwrap();
    for command in ["run", "drill"] {
        held.lock().unwrap();
        let mut child = std::process::Command::new(common::bin())
            .arg(command)
            .current_dir(p)
            .env_remove("OUGHTA_IS_RUNNING")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(2000));
        assert!(child.try_wait().unwrap().is_none(), "{command} waits");
        held.unlock().unwrap();
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "{command} never finished"
            );
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!(status.code(), Some(0), "{command}");
    }
    // While a run holds it, `oughta lock` doesn't wait: it exits 2.
    held.lock_shared().unwrap();
    let started = Instant::now();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("runs in progress; retry when they finish"),
        "{out}"
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    // Runs share it.
    assert_eq!(human(p, &["run"]).0, 0);
    assert_eq!(human(p, &["drill"]).0, 0);
    held.unlock().unwrap();
    assert_eq!(lock(p, &[]).0, 0);

    // The same with a real run in progress: it holds the run guard while it reads.
    let rig = format!(
        "def probe(ctx: ProbeContext, OUGHTA_SLEEP: str = \"\") -> Verdict:
    if OUGHTA_SLEEP:
        ctx.run_command({})
    return Verdict.Pass

def main() -> Rig:
    return Rig().probe(probe, timeout_in_ms = 120000)
",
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
    let started = Instant::now();
    let (code, out) = lock(p, &[]);
    let elapsed = started.elapsed();
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("runs in progress; retry when they finish"),
        "{out}"
    );
    assert!(elapsed < Duration::from_secs(10));
    assert_eq!(lock(p, &[]).0, 0);
}
