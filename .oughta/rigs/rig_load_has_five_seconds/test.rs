use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{status_text, unlocked};
use std::time::{Duration, Instant};

#[test]
fn rig_load_has_five_seconds() {
    let slow = "def spin() -> int:
    n = 0
    for i in range(1000000000):
        n += i
    return n

";
    // A slow top level and a slow main(), checking drift: each stopped at 5 s, BROKEN. `run`
    // checks drift first and never reads a BROKEN ought; a reading's own load is in unit.rs.
    for rig in [
        format!(
            "{slow}N = spin()

{PASS_PROBE}
def main() -> Rig:
    return Rig().probe(probe)
"
        ),
        format!(
            "{slow}{PASS_PROBE}
def main() -> Rig:
    spin()
    return Rig().probe(probe)
"
        ),
    ] {
        let dir = unlocked("always", &rig);
        let p = dir.path();
        let start = Instant::now();
        let text = status_text(p);
        let checking = start.elapsed();
        assert!(
            text.contains("BROKEN") && text.contains("timeout"),
            "{text}"
        );
        let start = Instant::now();
        let (code, row) = run_row(p, "x", &["--skip-cue", "--drift", "MISSING"], &[]);
        let running = start.elapsed();
        assert_eq!(code, 1, "{row}");
        assert_eq!(row["drift"], "BROKEN", "{row}");
        assert!(row.to_string().contains("timeout"), "{row}");
        for took in [checking, running] {
            assert!(
                took >= Duration::from_millis(4900) && took < Duration::from_secs(9),
                "{took:?}"
            );
        }
    }
}
