use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, human, json, write};

#[test]
fn history_stats_per_rig_version() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let line = |rig: &str, ms: Option<u64>, n: u32| {
        format!(
            "{{\"verdict\":\"PASS\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":{},\"read_at\":\"2026-01-01T00:00:{n:02}Z\",\"intent_hash\":\"sha256:i\",\"checked_hash\":\"sha256:w\",\"rig_hash\":\"sha256:{rig}\"}}\n",
            ms.map_or("null".to_string(), |m| m.to_string())
        )
    };
    let text = [
        line("aaaa", Some(100), 1),
        line("aaaa", Some(300), 2),
        line("aaaa", None, 3),
        line("aaaa", Some(200), 4),
        line("bbbb", Some(50), 5),
        line("bbbb", Some(70), 6),
    ]
    .concat();
    write(p, ".oughta/rigs/x/state/history.jsonl", &text);
    let stats = |args: &[&str]| -> Vec<(String, u64, u64, u64, u64)> {
        let mut all = vec!["history", "--stats"];
        all.extend(args);
        let (code, v) = json(p, &all);
        assert_eq!(code, 0, "{v}");
        v["stats"][0]["stats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["rig_hash"].as_str().unwrap().to_string(),
                    s["readings"].as_u64().unwrap(),
                    s["last_probe_ms"].as_u64().unwrap(),
                    s["median_probe_ms"].as_u64().unwrap(),
                    s["maximum_probe_ms"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        stats(&[]),
        [
            ("sha256:aaaa".to_string(), 3, 200, 200, 300),
            ("sha256:bbbb".to_string(), 2, 70, 60, 70),
        ]
    );
    assert_eq!(
        stats(&["-n", "3"]),
        [
            ("sha256:aaaa".to_string(), 1, 200, 200, 200),
            ("sha256:bbbb".to_string(), 2, 70, 60, 70),
        ]
    );
    let (code, out) = human(p, &["history", "--stats"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("rig aaaa · 3 readings · last 0.2s · median 0.2s · max 0.3s"),
        "{out}"
    );
}
