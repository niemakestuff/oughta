use crate::helpers::run_behaviors::*;

#[test]
fn skipped_drifted_verdict_says_its_drift() {
    let dir = project(
        &spec(&[("x", "when asked")], ""),
        &[("x", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    touch_rig(p, "x");
    assert_eq!(
        go(p, &["run", "x", "--skip-cue", "--drift", "MODIFIED"]).code,
        1
    );
    // The cue says not now: the last PASS shows, but it doesn't count while x is drifted.
    let o = go(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "PASS", "x");
    assert!(
        line.starts_with("✓ PASS     x  last reading ")
            && line.ends_with(" ago · cue skipped · drift MODIFIED"),
        "{line}"
    );
}
