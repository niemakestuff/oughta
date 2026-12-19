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
    // A slow top level and a slow main(), checking drift and in a reading: each stopped at 5 s.
    for rig in [
        format!(
            "{slow}N = spin()

{PASS_PROBE}
def main() -> Rig:
    return Rig().set_probe(probe)
"
        ),
        format!(
            "{slow}{PASS_PROBE}
def main() -> Rig:
    spin()
    return Rig().set_probe(probe)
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
        let reading = start.elapsed();
        assert_eq!(code, 1, "{row}");
        assert_eq!(row["drift"], "BROKEN", "{row}");
        assert!(row.to_string().contains("timeout"), "{row}");
        for took in [checking, reading] {
            assert!(
                took >= Duration::from_millis(4900) && took < Duration::from_secs(30),
                "{took:?}"
            );
        }
    }
}
