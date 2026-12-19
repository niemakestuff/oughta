use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{setup, unlocked};
use std::time::{Duration, Instant};

#[test]
fn fixed_time_limits_apply() {
    let spin = "def spin() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\n";
    let within = |took: Duration, low_ms: u64, high_ms: u64| {
        assert!(
            took >= Duration::from_millis(low_ms) && took < Duration::from_millis(high_ms),
            "{took:?}"
        );
    };
    // A cue is stopped after 1 second.
    let dir = setup(
        "hourly",
        &format!(
            "{spin}def cue(ctx: CueContext) -> bool:\n    return spin() > 0\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
        ),
    );
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(row["verdict"], "ERROR", "{row}");
    let cue_ms = row["cue_ms"].as_u64().unwrap_or(0);
    within(Duration::from_millis(cue_ms), 1000, 2000);
    // A drill is stopped after 5 seconds.
    let dir = unlocked(
        "always",
        &format!(
            "{spin}{PASS_PROBE}\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    spin()\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(3, Verdict.Pass), (5, Verdict.Fail)])\n"
        ),
    );
    let start = Instant::now();
    let (code, out) = drill(dir.path(), &["--drift", "MISSING"]);
    within(start.elapsed(), 4900, 15000);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("drill timeout"), "{out}");
    // A probe is stopped at its timeout_in_ms.
    let dir = setup(
        "always",
        &format!(
            "{spin}def probe(ctx: ProbeContext) -> Verdict:\n    spin()\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 2000)\n"
        ),
    );
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(
        (row["verdict"].as_str(), row["reason"].as_str()),
        (Some("ERROR"), Some("timeout")),
        "{row}"
    );
    within(
        Duration::from_millis(row["probe_ms"].as_u64().unwrap_or(0)),
        2000,
        3000,
    );
}
