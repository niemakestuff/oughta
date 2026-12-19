use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{lock, write};

#[test]
fn skip_before_first_reading() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/sk.yaml", "intent: s\nwhen: hourly\n");
    write(
        p,
        ".oughta/rigs/sk/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return False\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    run(p, &["run", "sk"]);
    let state = p.join(".oughta/rigs/sk/state");
    assert!(!state.join("last.json").exists());
    assert!(!state.join("history.jsonl").exists());
    let (_, text, _) = run(p, &["status", "sk"]);
    assert!(
        text.contains("OK") && text.contains("not read yet"),
        "{text}"
    );
    let (_, text, _) = run(p, &["history", "sk"]);
    assert!(text.contains("no readings yet"), "{text}");
}
