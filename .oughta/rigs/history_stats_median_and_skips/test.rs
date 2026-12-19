use crate::helpers::drift_behaviors::*;
use serde_json::Value;

#[test]
fn history_stats_median_and_skips() {
    let dir = with_history(&[
        hline("PASS", "", Some(100), "sha256:b", "2026-01-01T00:00:01Z"),
        hline("PASS", "", Some(100), "sha256:a", "2026-01-01T00:00:02Z"),
        hline(
            "ERROR",
            "cue failed",
            None,
            "sha256:a",
            "2026-01-01T00:00:03Z",
        ),
        hline("PASS", "", Some(201), "sha256:a", "2026-01-01T00:00:04Z"),
        hline("PASS", "", Some(300), "sha256:b", "2026-01-01T00:00:05Z"),
        hline("PASS", "", Some(50), "sha256:b", "2026-01-01T00:00:06Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    let stats: Vec<(String, u64, u64)> = v["stats"][0]["stats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["rig_hash"].as_str().unwrap().to_string(),
                s["readings"].as_u64().unwrap(),
                s["median_probe_ms"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        stats,
        [
            ("sha256:b".to_string(), 3, 100),
            ("sha256:a".to_string(), 2, 150),
        ]
    );
    // Hand-edited probe times as large as they go: the mean of the middle two doesn't overflow.
    let dir = with_history(&[
        hline(
            "PASS",
            "",
            Some(u64::MAX - 1),
            "sha256:a",
            "2026-01-01T00:00:01Z",
        ),
        hline(
            "PASS",
            "",
            Some(u64::MAX - 3),
            "sha256:a",
            "2026-01-01T00:00:02Z",
        ),
    ]);
    let (code, out, err) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["stats"][0]["stats"][0]["median_probe_ms"], u64::MAX - 2);
    // Readings with no probe time leave nothing to time: said as such, not as no readings.
    let dir = with_history(&[hline(
        "ERROR",
        "cue failed",
        None,
        "sha256:a",
        "2026-01-01T00:00:01Z",
    )]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats"]);
    assert_eq!(code, 0);
    assert_eq!(out, "no probe times yet\n");
}
