use crate::helpers::drift_behaviors::*;
use serde_json::{Value, json};

#[test]
fn history_json_lists_readings_oldest_first() {
    let lines = [
        hline("PASS", "", Some(1), "sha256:a", "2026-01-01T00:00:01Z"),
        // Stored fields come out as stored: control characters, DEL included, aren't dropped.
        hline(
            "FAIL",
            "no\u{7f}\u{1b}[31m",
            Some(2),
            "sha256:a",
            "2026-01-01T00:00:02Z",
        ),
        hline("PASS", "", Some(3), "sha256:a", "2026-01-01T00:00:03Z"),
    ];
    let dir = with_history(&lines);
    let (code, out, _) = cmd(dir.path(), &["history", "-n", "2", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    let want: Vec<Value> = lines[1..]
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        v,
        json!({ "history": [ { "name": "x", "readings": want } ] })
    );
}
