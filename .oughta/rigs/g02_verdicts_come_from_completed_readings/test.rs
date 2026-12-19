use crate::common;
use crate::helpers::run::*;
use common::sleep_cmd;
use std::time::{Duration, Instant};

#[test]
fn g02_verdicts_come_from_completed_readings() {
    let body = format!(
        "    ctx.run_command({})\n    return Verdict.Pass",
        sleep_cmd(30)
    );
    let dir = setup("always", &probe_rig("", &body, 500));
    let start = Instant::now();
    let (code, v, r) = verdict_of(dir.path());
    assert_eq!((code, v.as_str(), r.as_str()), (1, "ERROR", "timeout"));
    assert!(start.elapsed() < Duration::from_secs(20));
    // A probe that crashes after its side effects, reads the value of an Err, or loops in pure
    // Starlark past its limit: ERROR, and nothing it wrote is kept.
    for (body, timeout, reason) in [
        (
            "    ctx.write_store(1)\n    ctx.run_command([\"git\", \"--version\"])\n    fail(\"boom\")",
            10000,
            "boom",
        ),
        (
            "    ctx.write_store(1)\n    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Pass if r.value.exit_code == 0 else Verdict.Pass",
            10000,
            "value",
        ),
        (
            "    ctx.write_store(1)\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass",
            500,
            "timeout",
        ),
    ] {
        let dir = setup("always", &probe_rig("[int]", body, timeout));
        let (code, v, r) = verdict_of(dir.path());
        assert_eq!((code, v.as_str()), (1, "ERROR"), "{body}: {r}");
        assert!(r.contains(reason), "{body}: {r}");
        assert!(
            !dir.path().join(".oughta/rigs/x/state/store.json").exists(),
            "{body}"
        );
    }
}
