use crate::common;
use crate::helpers::drill::*;
use common::oughta;

#[test]
fn invalid_drill_cases_are_broken() {
    for (cases, why) in [
        ("[(3, Verdict.Pass)]", AT_LEAST_ONE_EACH),
        ("[(42, Verdict.Fail)]", AT_LEAST_ONE_EACH),
        (
            "[(\"3\", Verdict.Pass), (42, Verdict.Fail)]",
            "doesn't match",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Error)]",
            "expected must be",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Unknown(\"x\"))]",
            AT_LEAST_ONE_EACH,
        ),
        ("[(3, Verdict.Pass), 42]", "pair"),
    ] {
        let dir = project_with(&drill_rig(cases));
        let s = common::status_json(dir.path());
        assert_eq!(s["x"]["drift"], "BROKEN", "{cases}");
        let human = oughta(dir.path()).arg("status").output().unwrap();
        assert!(
            String::from_utf8_lossy(&human.stdout).contains(why),
            "{cases}"
        );
    }
    // A case expecting Fail with a text expects Fail.
    let dir = project_with(&drill_rig(
        "[(3, Verdict.Pass), (42, Verdict.Fail(\"is over 10\"))]",
    ));
    assert_eq!(common::drift_of(dir.path(), "x"), "MISSING");
    let no_param =
        drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]").replace("param: int", "n: int");
    let dir = project_with(&no_param);
    assert_eq!(common::drift_of(dir.path(), "x"), "BROKEN");
    // Structured input: a record, checked against param's type like any other input.
    let record_rig = |cases: &str| {
        format!(
            "Pair = record(a = int, b = int)\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: ProbeContext, param: Pair) -> Verdict:\n    if param.a + param.b <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"over 10\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
        )
    };
    let dir = project_with(&record_rig(
        "[(Pair(a = 1, b = 2), Verdict.Pass), (Pair(a = 9, b = 9), Verdict.Fail)]",
    ));
    assert_eq!(common::drift_of(dir.path(), "x"), "MISSING");
    let (code, out) = drill(dir.path(), &["--drift", "MISSING"]);
    assert!(out.contains("DRILL PASS"), "{code} {out}");
    let dir = project_with(&record_rig(
        "[(Pair(a = 1, b = 2), Verdict.Pass), ({\"a\": 9, \"b\": 9}, Verdict.Fail)]",
    ));
    assert_eq!(common::drift_of(dir.path(), "x"), "BROKEN");
    let human = oughta(dir.path()).arg("status").output().unwrap();
    let human = String::from_utf8_lossy(&human.stdout);
    assert!(human.contains("doesn't match"), "{human}");
}
