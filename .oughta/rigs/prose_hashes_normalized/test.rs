use crate::common;
use crate::helpers::lock_format::*;
use common::{drift_of, lock, write};

#[test]
fn prose_hashes_normalized() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: x\none:\n  intent: The first   thing.\n  checked: every hour\n";
    write(p, "oughts/top.yaml", spec);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(locked(p, "one", "intent_hash"), sha256(b"The first thing."));
    assert_eq!(locked(p, "one", "checked_hash"), sha256(b"every hour"));
    // Reformatting the YAML, or toggling wip off, never makes the ought stale.
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: >\n    The first\n      thing.\n  checked: \"  every\\n  hour \"\n  wip: false\n",
    );
    assert_eq!(drift_of(p, "one"), "OK");
    // A changed word does.
    write(p, "oughts/top.yaml", &spec.replace("first", "second"));
    assert_eq!(drift_of(p, "one"), "STALE");
}
