use crate::common;
use common::{human, lock, write};

#[test]
fn verbose_shows_output_and_cue_times() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: on every run\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    print(\"the probe looked\")\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    print(\"the drill probe looked at %d\" % param)\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"not 1\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    let cue_time = |out: &str| {
        out.split(" · cue ").nth(1).is_some_and(|rest| {
            rest.trim_start_matches(|c: char| c.is_ascii_digit())
                .starts_with("ms")
        })
    };
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        !out.contains("the probe looked") && !cue_time(&out),
        "{out}"
    );
    for flag in ["-v", "--verbose"] {
        let (code, out) = human(p, &["run", flag]);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("the probe looked") && cue_time(&out), "{out}");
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
                && out.contains("the drill probe looked at 2"),
            "{out}"
        );
    }
}
