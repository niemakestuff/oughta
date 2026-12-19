use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, human, lock};
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn runs_wait_for_lock_and_lock_never_waits() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let run_lock = p.join(".oughta/run.lock");
    // While `oughta lock` holds the project lock, run and drill wait for it.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&run_lock)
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
}
