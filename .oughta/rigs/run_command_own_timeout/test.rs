use crate::common;
use crate::helpers::rig::*;
use common::setup;
use std::time::{Duration, Instant};

#[test]
fn run_command_has_its_own_timeout() {
    let sleep = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    };
    let body = format!(
        "    r = ctx.run_command({sleep}, timeout_in_ms = 500)\n    return Verdict.Fail(\"%s %s\" % (r.is_ok, r.error.kind))"
    );
    let dir = setup("always", &probe_rig("", &body));
    let start = Instant::now();
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "False TimedOut".into())
    );
    assert!(start.elapsed() < Duration::from_secs(20));
}
