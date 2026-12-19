use crate::common;
use common::{lock, read, write};

#[test]
fn lock_never_reads_the_subject() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\nplain:\n  intent: Plain.\n  when: hourly\ndrilled:\n  intent: Drilled.\n  when: hourly\n",
    );
    // Cues and real probes that would fail if they ran.
    let plain = "def cue(ctx: CueContext) -> bool:\n    fail(\"cue ran\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n";
    let drilled = "def cue(ctx: CueContext) -> bool:\n    fail(\"cue ran\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    fail(\"probe ran\")\n\ndef judge(ctx: ProbeContext, param: int) -> Verdict:\n    if param > 10:\n        return Verdict.Fail(\"too big\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe).set_drill_probe(judge, cases = [(3, Verdict.Pass), (42, Verdict.Fail)])\n";
    write(p, ".oughta/rigs/plain/rig.star", plain);
    write(p, ".oughta/rigs/drilled/rig.star", drilled);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("ran"), "{out}");
    for name in ["plain", "drilled"] {
        assert!(
            !p.join(".oughta/rigs").join(name).join("state").exists(),
            "{name}: lock recorded a reading"
        );
        assert!(read(p, ".oughta/oughta.lock").contains(&format!("  {name}:")));
    }
}
