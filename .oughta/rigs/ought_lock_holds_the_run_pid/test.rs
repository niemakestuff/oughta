use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, sleep_cmd};
use std::time::{Duration, Instant};

#[test]
fn ought_lock_holds_the_run_pid() {
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd(4)
    );
    let dir = project_x(&rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let mut child = std::process::Command::new(common::bin())
        .arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let path = p.join(".oughta/rigs/x/state/.lock");
    let started = Instant::now();
    let mut seen = String::new();
    while started.elapsed() < Duration::from_secs(4) {
        // Windows doesn't let other processes read a locked range; the file is read after.
        if let Ok(text) = std::fs::read_to_string(&path)
            && !text.trim().is_empty()
        {
            seen = text;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let id = child.id();
    child.wait().unwrap();
    if seen.is_empty() {
        seen = std::fs::read_to_string(&path).unwrap();
    }
    assert_eq!(seen.trim(), id.to_string());
}
