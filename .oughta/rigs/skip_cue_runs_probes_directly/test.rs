use crate::common;
use common::{json, lock, write};
use serde_json::Value;

#[test]
fn skip_cue_runs_probes_directly() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: never, unless asked\ny:\n  intent: Y.\n  when: on request\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return False\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    fail(\"the cue ran\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["oughts"][0]["result"], "skipped", "{v}");
    assert_eq!(v["oughts"][1]["verdict"], "ERROR", "{v}");
    let (code, v) = json(p, &["run", "--skip-cue"]);
    assert_eq!(code, 0, "{v}");
    for row in v["oughts"].as_array().unwrap() {
        assert_eq!(
            (&row["result"], &row["verdict"], &row["cue_ms"]),
            (&Value::from("read"), &Value::from("PASS"), &Value::Null),
            "{v}"
        );
    }
}
