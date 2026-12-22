use crate::common;
use crate::helpers::workflow::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_summary_lists_requirement_changes() {
    let dir = locked_project();
    let p = dir.path();
    let spec = "intent: top\none:\n  intent: First thing, sharper.\n  checked: always\ntwo:\n  intent: Second thing.\n  checked: hourly\n  wip: true\nthree:\n  intent: Third thing.\n  checked: always\n";
    write(p, "oughts/top.yaml", spec);
    write(p, ".oughta/rigs/three/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &["one", "two", "three"]);
    assert_eq!(code, 0, "{out}");
    let summary = "Requirement changes to relay to the human, in plain words:\n  Added:\n    three: Third thing. (checked: always)\n  Changed:\n    one: First thing, sharper. (checked: always)\n  Deactivated (marked WIP, no longer checked):\n    two: Second thing. (checked: hourly)\n";
    assert!(out.contains(summary), "{out}");
    // A when-only change is a change too, shown with its current when.
    write(
        p,
        "oughts/top.yaml",
        &spec.replace("sharper.\n  checked: always", "sharper.\n  checked: hourly"),
    );
    let cue_rig = "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    write(p, ".oughta/rigs/one/rig.star", cue_rig);
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Changed:\n    one: First thing, sharper. (checked: hourly)\n"),
        "{out}"
    );
}
