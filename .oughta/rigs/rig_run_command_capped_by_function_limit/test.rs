use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;
use std::time::{Duration, Instant};

#[test]
fn rig_run_command_capped_by_function_limit() {
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    r = ctx.run_command({}, timeout_in_ms = 60000)\n    return Verdict.Fail(\"the probe went on after the command: %s\" % r)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 1000)\n",
        sleep_30()
    );
    let dir = setup("always", &rig);
    let start = Instant::now();
    assert_eq!(verdict(dir.path(), &[]), ("ERROR".into(), "timeout".into()));
    assert!(start.elapsed() < Duration::from_secs(20));
}
