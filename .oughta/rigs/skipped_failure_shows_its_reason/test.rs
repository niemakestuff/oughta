use crate::helpers::run_behaviors::*;

#[test]
fn skipped_failure_shows_its_reason() {
    let dir = project(
        &spec(&[("x", "when asked")], ""),
        &[("x", &cue_rig("    return Verdict.Fail(\"bad\")"))],
    );
    let p = dir.path();
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 1);
    let o = go(p, &["run"]);
    assert_eq!(o.code, 1);
    let (line, after) = line_of(&o.stdout, "✗", "FAIL", "x");
    assert!(
        line.starts_with("✗ FAIL     x  last reading ") && line.ends_with(" ago · cue skipped"),
        "{line}"
    );
    assert_eq!(after[0], "           bad");
    let o = go(p, &["run", "-v"]);
    let (line, _) = line_of(&o.stdout, "✗", "FAIL", "x");
    let cue = line.rsplit_once(" · cue skipped · cue ").unwrap().1;
    assert!(
        cue.ends_with("ms") && cue[..cue.len() - 2].parse::<u64>().is_ok(),
        "{line}"
    );
}
