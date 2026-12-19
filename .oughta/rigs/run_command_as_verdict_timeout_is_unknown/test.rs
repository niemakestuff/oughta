use crate::helpers::design_and_mechanisms::*;
use std::time::Duration;

#[test]
fn run_command_as_verdict_timeout_is_unknown() {
    let rig = probe_rig(
        "",
        &format!(
            "    return ctx.run_command_as_verdict({}, timeout_in_ms = 500)",
            sleep_30()
        ),
    );
    let dir = locked(&[("x", "always", &rig)]);
    let started = std::time::Instant::now();
    let (v, reason) = verdict(dir.path(), "x", &["run"], &[]);
    assert_eq!(v, "UNKNOWN", "{reason}");
    let program = if cfg!(windows) { "powershell" } else { "sleep" };
    assert_eq!(reason, format!("`{program}` didn't finish within 500 ms"));
    assert!(started.elapsed() < Duration::from_secs(20));
}
