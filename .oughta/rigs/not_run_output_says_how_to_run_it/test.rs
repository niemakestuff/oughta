use crate::common;
use crate::helpers::wording::*;
use common::write;
use std::path::Path;

#[test]
fn not_run_output_says_how_to_run_it() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/billing.yaml",
        "intent: Billing is right.\n\nrefund_window:\n  intent: Refunds work for 30 days.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        common::PASSING_RIG,
    );
    let text = stdout(p, &["run"]);
    for needed in [
        "E0201: refund_window is MISSING",
        "then run: oughta lock refund_window",
    ] {
        assert!(text.contains(needed), "run output lacks {needed}:\n{text}");
    }
    // For MISSING, the command comes last, right after the summary.
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() >= 2, "{text}");
    assert!(lines[lines.len() - 2].starts_with("1 missing · "), "{text}");
    assert_eq!(
        lines[lines.len() - 1],
        "To run it anyway: oughta run refund_window --skip-cue --drift MISSING",
        "{text}"
    );
    assert_eq!(text.matches("anyway").count(), 1, "{text}");
    // For STALE and MODIFIED, it's under the ought's row, indented, after its error code and
    // before the summary.
    let under_the_row = |text: &str, drift: &str, code: &str| {
        let lines: Vec<&str> = text.lines().collect();
        let row = lines
            .iter()
            .position(|l| !l.starts_with(' ') && l.contains("refund_window") && l.contains(drift))
            .unwrap_or_else(|| panic!("no {drift} row:\n{text}"));
        let hint = format!("To run it anyway: oughta run refund_window --skip-cue --drift {drift}");
        let at = lines
            .iter()
            .position(|l| l.trim_start() == hint)
            .unwrap_or_else(|| panic!("run output lacks {hint}:\n{text}"));
        let summary = lines
            .iter()
            .position(|l| l.starts_with(&format!("1 {} · ", drift.to_lowercase())))
            .unwrap_or_else(|| panic!("no summary:\n{text}"));
        assert!(row < at && at < summary, "{text}");
        assert!(
            lines[row + 1..=at].iter().all(|l| l.starts_with(' ')),
            "{text}"
        );
        let error = format!("{code}: refund_window is {drift}");
        assert!(
            lines[row + 1..at]
                .iter()
                .any(|l| l.trim_start().starts_with(&error)),
            "{text}"
        );
        assert_eq!(text.matches("anyway").count(), 1, "{text}");
    };
    // STALE and MODIFIED say the same; BROKEN can't run, so it gives only the fix.
    let lock = |p: &Path| {
        let (code, out) = common::lock(p, &[]);
        assert_eq!(code, 0, "{out}");
    };
    lock(p);
    write(
        p,
        "oughts/billing.yaml",
        "intent: Billing is right.\n\nrefund_window:\n  intent: Refunds work for 31 days.\n  checked: always\n",
    );
    let text = stdout(p, &["run"]);
    assert!(
        text.contains("then run: oughta lock refund_window"),
        "{text}"
    );
    under_the_row(&text, "STALE", "E0203");
    lock(p);
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        &format!("{}# changed\n", common::PASSING_RIG),
    );
    let text = stdout(p, &["run"]);
    assert!(
        text.contains("then run: oughta lock refund_window"),
        "{text}"
    );
    under_the_row(&text, "MODIFIED", "E0204");
    write(p, ".oughta/rigs/refund_window/rig.star", "def main(:\n");
    let text = stdout(p, &["run"]);
    assert!(
        text.contains("E0205: refund_window is BROKEN")
            && text.contains("then run: oughta lock refund_window"),
        "{text}"
    );
    assert!(!text.contains("anyway"), "{text}");
}
