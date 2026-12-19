use crate::helpers::drift_behaviors::*;

#[test]
fn history_reading_lines() {
    let dir = with_history(&[
        hline("PASS", "", Some(1234), "sha256:a", "2026-01-01T00:00:01Z"),
        hline("FAIL", "too big", None, "sha256:a", "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(
        lines[0].starts_with("✗ FAIL") && lines[0].contains(" x "),
        "{out}"
    );
    assert!(lines[0].ends_with("d ago · cue"), "{out}");
    assert_eq!(lines[1].trim(), "too big", "{out}");
    assert!(lines[2].starts_with("✓ PASS"), "{out}");
    assert!(lines[2].ends_with("d ago · 1.2s"), "{out}");
}
