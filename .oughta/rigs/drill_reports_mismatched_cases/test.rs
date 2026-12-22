use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, json, write};

#[test]
fn drill_reports_mismatched_cases() {
    let rig = "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return judge(3)\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    return judge(param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = CASES)\n";
    let dir = one(
        "always",
        &format!("CASES = [(3, Verdict.Pass), (42, Verdict.Fail)]\n{rig}"),
    );
    let p = dir.path();
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ DRILL PASS x"), "{out}");
    let (_, v) = json(p, &["drill"]);
    assert_eq!(
        common::drill_outcome(&v["oughts"][0]),
        Some("DRILL PASS"),
        "{v}"
    );
    assert!(
        v["oughts"][0].get("verdict").is_none(),
        "never a verdict: {v}"
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("CASES = [(42, Verdict.Pass), (3, Verdict.Pass), (5, Verdict.Fail)]\n{rig}"),
    );
    let (code, out) = human(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ DRILL FAIL x"), "{out}");
    assert!(
        out.contains("case 1: expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(out.contains("case 3: expected Fail, got Pass"), "{out}");
    assert!(!out.contains("case 2"), "{out}");
    let (_, v) = json(p, &["drill", "--drift", "MODIFIED"]);
    let row = &v["oughts"][0];
    assert_eq!(common::drill_outcome(row), Some("DRILL FAIL"), "{v}");
    assert!(row.get("verdict").is_none(), "never a verdict: {v}");
    let cases: Vec<i64> = row["mismatches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["case"].as_i64().unwrap())
        .collect();
    assert_eq!(cases, [1, 3]);
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded"
    );
}
