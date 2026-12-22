use crate::helpers::drift_behaviors::*;
use serde_json::{Value, json};

#[test]
fn history_stats_format() {
    let rig = "sha256:0123456789abcdef0123456789abcdef";
    let dir = with_history(&[
        hline("PASS", "", Some(1000), rig, "2026-01-01T00:00:01Z"),
        hline("PASS", "", Some(3050), rig, "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats"]);
    assert_eq!(code, 0);
    assert!(
        // 3050ms rounds half up to 3.1s, 2025ms down to 2.0s.
        out.contains(" x  rig 0123456789ab · 2 readings · last 3.1s · median 2.0s · max 3.1s\n"),
        "{out}"
    );
    let (code, out, _) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v,
        json!({ "stats": [ { "name": "x", "stats": [ {
            "rig_hash": rig, "readings": 2, "last_probe_ms": 3050,
            "median_probe_ms": 2025, "maximum_probe_ms": 3050,
        } ] } ] })
    );
}
