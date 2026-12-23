use crate::common;
use common::{human, lock, write};

#[test]
fn verbose_shows_output_and_cue_times() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: on every run\ny:\n  intent: Y.\n  checked: on every run\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    print(\"the probe looked\")\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    print(\"the drill probe looked at %d\" % param)\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"not 1\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    // y has no drill probe: drill reads its probe instead.
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    print(\"y's probe looked\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &["x", "y"]).0, 0);
    // The number of cue times shown, one per ought that called its cue.
    let cue_time = |out: &str| {
        out.split(" · cue ")
            .skip(1)
            .filter(|rest| {
                rest.trim_start_matches(|c: char| c.is_ascii_digit())
                    .starts_with("ms")
            })
            .count()
    };
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("looked") && cue_time(&out) == 0, "{out}");
    for flag in ["-v", "--verbose"] {
        let (code, out) = human(p, &["run", flag]);
        assert_eq!(code, 0, "{out}");
        assert!(
            out.contains("the probe looked")
                && out.contains("y's probe looked")
                && cue_time(&out) == 2,
            "{out}"
        );
    }
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("DRILL PASS") && !out.contains("looked"),
        "{out}"
    );
    for flag in ["-v", "--verbose"] {
        let (code, out) = human(p, &["drill", flag]);
        assert_eq!(code, 0, "{out}");
        assert!(
            out.contains("the drill probe looked at 1")
                && out.contains("the drill probe looked at 2")
                && out.contains("y's probe looked"),
            "{out}"
        );
    }
}
