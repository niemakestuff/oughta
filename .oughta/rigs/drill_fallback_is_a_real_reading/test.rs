use crate::common;
use crate::helpers::drill::*;
use common::{lock, read, write};

#[test]
fn drill_falls_back_to_the_real_probe() {
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    print(\"looked\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = project_with(rig);
    let p = dir.path();
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("PASS") && !out.contains("DRILL PASS"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
    // A fallback that hits the drill limit is ERROR (drill timeout) and not recorded.
    let slow = "def probe(ctx: ProbeContext) -> Verdict:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 600000)\n";
    write(p, ".oughta/rigs/x/rig.star", slow);
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("(drill timeout)"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}
