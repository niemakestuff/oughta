use crate::helpers::drift_behaviors::*;

#[test]
fn history_unknown_verdict_shown_as_error() {
    let dir = with_history(&[hline("MAYBE", "", Some(10), "sha256:a", "yesterday")]);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    let line = out.lines().next().unwrap();
    assert!(line.starts_with("✗ ERROR"), "{out}");
    assert!(line.ends_with(" x  yesterday · 0.0s"), "{out}");
}
