use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, write};

#[test]
fn drill_never_runs_cues() {
    let cue = "def cue(ctx: CueContext) -> bool:\n    fail(\"the cue ran\")\n\n";
    let dir = one(
        "on request",
        &format!(
            "{cue}def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
        ),
    );
    let p = dir.path();
    // The real run calls the cue, and it fails.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1);
    assert!(out.contains("the cue ran"), "{out}");
    // The drill fallback takes a real reading without it.
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("✓ PASS") && !out.contains("the cue ran"),
        "{out}"
    );
    // And so does a drill probe.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{cue}def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    );
    let (code, out) = human(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "drift counts: {out}");
    assert!(
        out.contains("DRILL PASS") && !out.contains("the cue ran"),
        "{out}"
    );
}
