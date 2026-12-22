use crate::common;
use crate::helpers::workflow::*;
use common::{lock, write};

#[test]
fn lock_summary_intent_only_changes() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing, sharper."),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Changed:\n    one: First thing, sharper. (checked: always)\n"),
        "{out}"
    );
    assert!(
        out.ends_with("\nIntent or checked changed, rig unchanged: one\n"),
        "{out}"
    );
    assert!(!out.contains("Rig changed"), "{out}");
    // A when-only change, with the rig unchanged, is listed the same way.
    let cue_rig = "def cue(ctx: CueContext) -> bool:
    return True

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";
    let hourly = SPEC.replacen("checked: always", "checked: hourly", 1);
    write(p, "oughts/top.yaml", &hourly);
    write(p, ".oughta/rigs/one/rig.star", cue_rig);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    write(
        p,
        "oughts/top.yaml",
        &hourly.replace("checked: hourly", "checked: every two hours"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "  Changed:
    one: First thing. (checked: every two hours)
"
        ),
        "{out}"
    );
    assert!(
        out.ends_with(
            "
Intent or checked changed, rig unchanged: one
"
        ),
        "{out}"
    );
}
