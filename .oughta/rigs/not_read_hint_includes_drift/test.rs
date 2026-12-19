use crate::helpers::run_behaviors::*;

#[test]
fn not_read_hint_includes_drift() {
    let dir = project(
        &spec(&[("x", "when asked"), ("y", "when asked")], ""),
        &[
            ("x", &cue_rig("    return Verdict.Pass")),
            ("y", &cue_rig("    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    touch_rig(p, "x");
    let o = go(p, &["run", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1);
    let (line, after) = line_of(&o.stdout, "?", "NOT READ", "x");
    assert!(line.ends_with("  cue skipped"), "{line}");
    assert_eq!(
        after[0],
        "           no reading under the current rig: oughta run x --skip-cue --drift MODIFIED"
    );
    let (_, after) = line_of(&o.stdout, "?", "NOT READ", "y");
    assert_eq!(
        after[0],
        "           no reading under the current rig: oughta run y --skip-cue"
    );
}
