use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{json, unlocked};

/// The case numbers `oughta drill` reports as mismatched for a rig with `cases`.
fn mismatched(cases: &str) -> Vec<i64> {
    let body = "    if param < 0:\n        return Verdict.Unknown(\"no reading for %d\" % param)\n    return judge(param)";
    let dir = unlocked("always", &drill_rig(body, cases));
    let (_, v) = json(dir.path(), &["drill", "--drift", "MISSING"]);
    let row = &v["oughts"][0];
    assert_eq!(row["result"], "drilled", "{row}");
    row["mismatches"]
        .as_array()
        .unwrap_or_else(|| panic!("{row}"))
        .iter()
        .map(|m| m["case"].as_i64().unwrap())
        .collect()
}

#[test]
fn drill_case_expects_reason_text() {
    // A text the reason contains matches; a bare kind matches any reason.
    assert_eq!(
        mismatched(
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"is over 10\")), (11, Verdict.Fail), (12, Verdict.Fail(\"12 is over 10\")), (-1, Verdict.Unknown(\"no reading\")), (-2, Verdict.Unknown)]"
        ),
        Vec::<i64>::new()
    );
    // The right kind with a reason that lacks the text is a mismatch, and letter case counts.
    // The wrong kind is a mismatch whatever the text.
    assert_eq!(
        mismatched(
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"is under 10\")), (11, Verdict.Fail(\"IS OVER 10\")), (-1, Verdict.Unknown(\"offline\")), (5, Verdict.Fail(\"over\")), (-3, Verdict.Fail(\"no reading\")), (13, Verdict.Unknown(\"over\"))]"
        ),
        [2, 3, 4, 5, 6, 7]
    );
}
