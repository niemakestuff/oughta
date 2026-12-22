use crate::common;
use crate::helpers::run_behaviors::*;
use common::write;

#[test]
fn drill_json_rows() {
    let dir = project(
        &spec(
            &[
                ("dp", "always"),
                ("df", "always"),
                ("dt", "always"),
                ("de", "always"),
            ],
            "",
        ),
        &[
            ("dp", DRILL_RIG),
            ("df", &DRILL_RIG.replace("flag.txt", "other.txt")),
            (
                "dt",
                &DRILL_RIG.replace("(50, Verdict.Fail)", "(50, Verdict.Fail(\"too small\"))"),
            ),
            ("de", DRILL_ERROR_RIG),
        ],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    let (_, v) = json(p, &["drill", "--drift", "MISSING"]);
    let dp = row(&v, "dp");
    assert_eq!(
        keys(dp),
        ["name", "drift", "passing", "result", "output", "mismatches"]
    );
    assert_eq!(dp["mismatches"], serde_json::json!([]));
    let df = row(&v, "df");
    assert_eq!(
        df["mismatches"],
        serde_json::json!([{ "case": 1, "expected": "PASS", "expected_reason_contains": null, "got": "FAIL", "reason": "101 is too big" }])
    );
    let dt = row(&v, "dt");
    assert_eq!(
        dt["mismatches"],
        serde_json::json!([{ "case": 2, "expected": "FAIL", "expected_reason_contains": "too small", "got": "FAIL", "reason": "50 is too big" }])
    );
    let de = row(&v, "de");
    assert_eq!(
        keys(de),
        ["name", "drift", "passing", "result", "output", "reason"]
    );
    assert!(
        de["reason"].as_str().unwrap().contains("case broke"),
        "{de}"
    );
}
