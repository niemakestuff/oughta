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
        "To run it anyway: oughta run refund_window --skip-cue --drift MISSING",
    ] {
        assert!(text.contains(needed), "run output lacks {needed}:\n{text}");
    }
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
    for needed in [
        "E0203: refund_window is STALE",
        "then run: oughta lock refund_window",
        "To run it anyway: oughta run refund_window --skip-cue --drift STALE",
    ] {
        assert!(text.contains(needed), "run output lacks {needed}:\n{text}");
    }
    lock(p);
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        &format!("{}# changed\n", common::PASSING_RIG),
    );
    let text = stdout(p, &["run"]);
    for needed in [
        "E0204: refund_window is MODIFIED",
        "then run: oughta lock refund_window",
        "To run it anyway: oughta run refund_window --skip-cue --drift MODIFIED",
    ] {
        assert!(text.contains(needed), "run output lacks {needed}:\n{text}");
    }
    write(p, ".oughta/rigs/refund_window/rig.star", "def main(:\n");
    let text = stdout(p, &["run"]);
    assert!(
        text.contains("E0205: refund_window is BROKEN")
            && text.contains("then run: oughta lock refund_window"),
        "{text}"
    );
    assert!(!text.contains("anyway"), "{text}");
}
