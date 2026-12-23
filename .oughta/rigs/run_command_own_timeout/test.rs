use crate::common;
use crate::helpers::rig::*;
use common::{setup, sleep_cmd};
use std::time::Duration;

#[test]
fn run_command_has_its_own_timeout() {
    // The limit comes from OUGHTA_LIMIT, so one locked rig runs with two of them.
    let body = format!(
        "    r = ctx.run_command({}, timeout_in_ms = int(OUGHTA_LIMIT))\n    return Verdict.Fail(\"%s %s\" % (r.is_ok, r.error.kind))",
        sleep_cmd(30)
    );
    let dir = setup("always", &probe_rig(", OUGHTA_LIMIT: str = \"500\"", &body));
    // The probe's own time, which leaves out oughta's start: under load, that alone can take
    // longer than the margins below.
    let took = |limit: &str| {
        let (_, row) = run_x(dir.path(), &[], &[("OUGHTA_LIMIT", limit)]);
        assert_eq!(
            (row["verdict"].as_str(), row["reason"].as_str()),
            (Some("FAIL"), Some("False TimedOut")),
            "{limit}: {row}"
        );
        Duration::from_millis(row["probe_ms"].as_u64().unwrap_or_else(|| panic!("{row}")))
    };
    let short = took("500");
    let long = took("3000");
    // Stopped at the limit, not before it nor at some other limit: the 2.5 s between the two
    // limits shows between the two probes.
    assert!(short >= Duration::from_millis(500), "{short:?}");
    assert!(short < Duration::from_secs(10), "{short:?}");
    let more = long.saturating_sub(short);
    assert!(
        more >= Duration::from_secs(2) && more < Duration::from_millis(4500),
        "500 ms took {short:?}, 3000 ms took {long:?}"
    );
}
