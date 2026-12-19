use crate::helpers::drift_behaviors::*;
use serde_json::Value;

#[test]
fn history_unreadable_line_warning() {
    let dir = with_history(&[
        hline("PASS", "", Some(10), "sha256:a", "2026-01-01T00:00:01Z"),
        "not a reading\n".into(),
        "\n".into(),
        hline("PASS", "", Some(20), "sha256:a", "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, err) = cmd(dir.path(), &["history", "--format", "json"]);
    assert_eq!(code, 0);
    assert_eq!(
        err,
        "warning: skipped unreadable line 2 of .oughta/rigs/x/state/history.jsonl\n"
    );
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["history"][0]["readings"].as_array().unwrap().len(), 2);
}
