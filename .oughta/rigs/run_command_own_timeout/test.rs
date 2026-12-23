use crate::common;
use crate::helpers::rig::*;
use common::{setup, sleep_cmd};
use std::time::{Duration, Instant};

#[test]
fn run_command_has_its_own_timeout() {
    // The limit comes from OUGHTA_LIMIT, so one locked rig runs with two of them.
    let body = format!(
        "    r = ctx.run_command({}, timeout_in_ms = int(OUGHTA_LIMIT))\n    return Verdict.Fail(\"%s %s\" % (r.is_ok, r.error.kind))",
        sleep_cmd(30)
    );
    let dir = setup("always", &probe_rig(", OUGHTA_LIMIT: str = \"500\"", &body));
    let took = |limit: &str| {
        let start = Instant::now();
        assert_eq!(
            verdict(dir.path(), &[("OUGHTA_LIMIT", limit)]),
            ("FAIL".into(), "False TimedOut".into()),
            "{limit}"
        );
        start.elapsed()
    };
    let short = took("500");
    let long = took("3000");
    // Stopped at the limit, not before it nor at some other limit: the 2.5 s between the two
    // limits shows between the two runs, whatever oughta's own start takes.
    assert!(short >= Duration::from_millis(500), "{short:?}");
    assert!(short < Duration::from_secs(10), "{short:?}");
    let more = long.saturating_sub(short);
    assert!(
        more >= Duration::from_secs(2) && more < Duration::from_millis(4500),
        "500 ms took {short:?}, 3000 ms took {long:?}"
    );
}
