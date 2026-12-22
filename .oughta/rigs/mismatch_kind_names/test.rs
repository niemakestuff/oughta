use crate::common;
use crate::helpers::rig_runtime::*;
use common::{oughta, unlocked};

#[test]
fn mismatch_kind_names() {
    let dir = unlocked(
        "always",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]"),
    );
    let p = dir.path();
    let r = row(p, "drill", &["--drift", "MISSING"], &[]);
    assert_eq!(common::drill_outcome(&r), Some("DRILL FAIL"), "{r}");
    assert_eq!(r["mismatches"][0]["expected"], "PASS");
    assert_eq!(r["mismatches"][0]["got"], "FAIL");
    assert_eq!(r["mismatches"][1]["expected"], "FAIL");
    assert_eq!(r["mismatches"][1]["got"], "PASS");
    let out = oughta(p)
        .args(["drill", "x", "--drift", "MISSING"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("case 2: expected Pass, got Fail"), "{text}");
    assert!(text.contains("case 3: expected Fail, got Pass"), "{text}");
    // Unknown, in both forms.
    let dir = unlocked(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Unknown(\"can't tell\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    );
    let p = dir.path();
    let r = row(p, "drill", &["--drift", "MISSING"], &[]);
    assert_eq!(r["mismatches"][0]["expected"], "FAIL", "{r}");
    assert_eq!(r["mismatches"][0]["got"], "UNKNOWN", "{r}");
    let out = oughta(p)
        .args(["drill", "x", "--drift", "MISSING"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("case 2: expected Fail, got Unknown"),
        "{text}"
    );
}
