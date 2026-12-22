use crate::common;
use crate::helpers::run_behaviors::*;
use common::oughta;
use serde_json::Value;

#[test]
fn run_json_read_rows() {
    let dir = project(
        &spec(&[("x", "always"), ("c", "when asked")], ""),
        &[
            (
                "x",
                &rig("    print(\"hi\\x7f\")\n    return Verdict.Fail(\"bad\\x7f\\x1b[31m\")"),
            ),
            ("c", &cue_rig("    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_FIRE", "yes")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let fields = [
        "name",
        "drift",
        "passing",
        "result",
        "verdict",
        "reason",
        "cue_ms",
        "probe_ms",
        "output",
        "outside_tests",
    ];
    let x = row(&v, "x");
    assert_eq!(keys(x), fields);
    assert_eq!(x["verdict"], "FAIL");
    // As the probe gave them: control characters, DEL included, aren't dropped.
    assert_eq!(x["reason"], "bad\u{7f}\u{1b}[31m");
    assert!(x["cue_ms"].is_null(), "no cue: {x}");
    assert!(x["probe_ms"].is_u64(), "{x}");
    assert_eq!(x["output"], "hi\u{7f}\n");
    assert_eq!(x["outside_tests"], Value::Array(Vec::new()));
    let c = row(&v, "c");
    assert_eq!(keys(c), fields);
    assert!(c["cue_ms"].is_u64(), "{c}");
    assert_eq!(
        (c["verdict"].as_str(), c["reason"].as_str()),
        (Some("PASS"), Some(""))
    );
}
