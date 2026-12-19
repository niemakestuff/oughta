use crate::common;
use crate::helpers::drill::*;
use common::{lock, read};

#[test]
fn drill_fallback_keeps_the_probe_timeout() {
    // The probe's own 300 ms limit holds under drill's 5 seconds, as it does under run.
    let slow = "def probe(ctx: ProbeContext) -> Verdict:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 300)\n";
    let dir = project_with(slow);
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    let started = std::time::Instant::now();
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("ERROR") && out.contains("(timeout)") && !out.contains("drill timeout"),
        "{out}"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(4),
        "{out}"
    );
    // Recorded like the same reading of run.
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert_eq!(history.lines().count(), 1, "{history}");
    assert!(history.contains("ERROR"), "{history}");
}
