use crate::common;
use common::{human, json, lock, read, write};
use serde_json::Value;

#[test]
fn status_shows_drift_and_last_verdicts_and_runs_nothing() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nx:\n  intent: X.\n  when: always\n";
    write(p, "oughts/t.yaml", spec);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"too big\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let (code, s) = json(p, &["status"]);
    assert_eq!(code, 0);
    assert_eq!(
        (&s["oughts"][1]["drift"], &s["oughts"][1]["verdict"]),
        (&Value::from("MISSING"), &Value::Null),
        "{s}"
    );
    assert_eq!(lock(p, &[]).0, 0);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0);
    assert!(out.contains("not read yet"), "{out}");
    // Nothing ran: no cue, no probe, no state.
    assert!(!p.join(".oughta/rigs/x/state").exists());
    assert_eq!(human(p, &["run"]).0, 1);
    let (code, out) = human(p, &["status"]);
    assert_eq!(code, 0, "status exits 0 even when an ought fails");
    assert!(out.contains("✗ FAIL") && out.contains(" ago"), "{out}");
    let (_, s) = json(p, &["status"]);
    assert_eq!(s["oughts"][1]["verdict"], "FAIL", "{s}");
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    human(p, &["status"]);
    assert_eq!(read(p, ".oughta/rigs/x/state/history.jsonl"), history);
    // A drifted ought shows its drift instead of a verdict that no longer counts.
    write(p, "oughts/t.yaml", &spec.replace("X.", "X, changed."));
    let (_, out) = human(p, &["status"]);
    assert!(
        out.contains("! STALE") && out.contains("intent changed since lock"),
        "{out}"
    );
    let (_, s) = json(p, &["status"]);
    assert_eq!(s["oughts"][1]["verdict"], Value::Null, "{s}");
    // An ought whose cue leaves a file behind: status never calls it, run does.
    write(
        p,
        "oughts/t.yaml",
        &format!("{spec}y:\n  intent: Y.\n  when: every hour\n"),
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "def cue(ctx: CueContext[str]) -> bool:\n    ctx.run_command([\"git\", \"config\", \"--file\", \"cue_ran.cfg\", \"a.b\", \"c\"])\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    for args in [
        &["status"][..],
        &["status", "-v"],
        &["status", "--format", "json"],
    ] {
        assert_eq!(human(p, args).0, 0, "{args:?}");
    }
    assert!(!p.join("cue_ran.cfg").exists(), "status called a cue");
    assert!(!p.join(".oughta/rigs/y/state").exists(), "status read y");
    assert_eq!(human(p, &["run", "y"]).0, 0);
    assert!(p.join("cue_ran.cfg").exists(), "the cue leaves a file");
}
