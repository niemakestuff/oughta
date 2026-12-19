use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn e0201_missing_says_whether_a_rig_exists() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    let text = run_text(p);
    assert!(
        text.contains("E0201: one is MISSING: it has no rig yet. Build .oughta/rigs/one/rig.star, then run: oughta lock one"),
        "{text}"
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let text = run_text(p);
    assert!(
        text.contains("E0201: one is MISSING: its rig isn't locked yet. Check it with its drill cases, then run: oughta lock one"),
        "{text}"
    );
    assert!(
        text.contains("To run it anyway: oughta run one --skip-cue --drift MISSING"),
        "{text}"
    );
}
