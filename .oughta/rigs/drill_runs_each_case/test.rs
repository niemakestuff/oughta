use crate::common;
use crate::helpers::drill::*;
use common::{lock, oughta, read, write};
use serde_json::Value;

#[test]
fn drill_runs_cases_and_records_nothing() {
    let dir = project_with(&drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"));
    let p = dir.path();
    let (code, out) = drill(p, &["--drift", "MISSING"]);
    assert_eq!(code, 1, "drift still counts: {out}");
    assert!(out.contains("DRILL PASS"), "{out}");
    assert_eq!(lock(p, &["x"]).0, 0);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!p.join(".oughta/rigs/x/state").exists());

    // Each case is called once, in turn, with its input, and a kind that differs is a mismatch,
    // and so is a reason without the text a case expects.
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    print(\"case %d\" % param)\n    if param > 10:\n        return Verdict.Fail(\"big\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail), (43, Verdict.Fail(\"big\")), (44, Verdict.Fail(\"small\"))])\n";
    let dir = project_with(rig);
    let p = dir.path();
    let out = oughta(p)
        .args(["drill", "--drift", "MISSING", "--format", "json"])
        .output()
        .unwrap();
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    let row = &doc["oughts"][0];
    assert_eq!(common::drill_outcome(row), Some("DRILL FAIL"), "{row}");
    assert_eq!(
        row["output"], "case 3\ncase 42\ncase 5\ncase 43\ncase 44\n",
        "{row}"
    );
    let mismatches: Vec<(i64, &str, &str)> = row["mismatches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["case"].as_i64().unwrap(),
                m["expected"].as_str().unwrap(),
                m["got"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        mismatches,
        [
            (2, "PASS", "FAIL"),
            (3, "FAIL", "PASS"),
            (5, "FAIL", "FAIL")
        ]
    );
}

#[test]
fn drill_falls_back_to_the_real_probe() {
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    print(\"looked\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_with(rig);
    let p = dir.path();
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("PASS") && !out.contains("DRILL PASS"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
    // A fallback that hits the drill limit is ERROR (drill timeout) and not recorded.
    let slow = "def probe(ctx: ProbeContext) -> Verdict:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n";
    write(p, ".oughta/rigs/x/rig.star", slow);
    lock(p, &["x"]);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("(drill timeout)"), "{out}");
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}
