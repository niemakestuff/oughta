use crate::common;
use common::{PASSING_RIG, human, json, lock, write};
use serde_json::Value;

#[test]
fn history_lists_recent_readings() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\ny:\n  intent: Y.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/y/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    // 25 readings each: x's reasons are "reading N", y's "y reading N".
    for (name, prefix) in [("x", ""), ("y", "y ")] {
        let mut lines = String::new();
        for n in 1..=25 {
            lines.push_str(&format!(
                "{{\"verdict\":\"FAIL\",\"reason\":\"{prefix}reading {n}\",\"cue_ms\":null,\"probe_ms\":{n},\"read_at\":\"2026-01-01T00:00:{n:02}Z\",\"intent_hash\":\"sha256:i\",\"checked_hash\":\"sha256:w\",\"rig_hash\":\"sha256:r\"}}\n"
            ));
        }
        write(
            p,
            &format!(".oughta/rigs/{name}/state/history.jsonl"),
            &lines,
        );
    }
    let reasons = |v: &Value, at: usize| -> Vec<String> {
        v["history"][at]["readings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["reason"].as_str().unwrap().to_string())
            .collect()
    };
    let (code, v) = json(p, &["history"]);
    assert_eq!(code, 0);
    // The default is the last 20 of each ought, not 20 in all.
    for (at, prefix) in [(0, ""), (1, "y ")] {
        let all = reasons(&v, at);
        assert_eq!(all.len(), 20, "the default is 20 per ought: {all:?}");
        assert_eq!(
            (all[0].clone(), all[19].clone()),
            (format!("{prefix}reading 6"), format!("{prefix}reading 25"))
        );
    }
    let (_, v) = json(p, &["history", "x", "-n", "3"]);
    assert_eq!(reasons(&v, 0), ["reading 23", "reading 24", "reading 25"]);
    // Human output: newest first, 20 per ought by default.
    let (code, out) = human(p, &["history"]);
    assert_eq!(code, 0);
    for prefix in ["", "y "] {
        let shown: Vec<&str> = out
            .lines()
            .map(str::trim)
            .filter(|l| {
                l.strip_prefix(prefix)
                    .is_some_and(|r| r.starts_with("reading "))
            })
            .collect();
        let expected: Vec<String> = (6..=25)
            .rev()
            .map(|n| format!("{prefix}reading {n}"))
            .collect();
        assert_eq!(shown, expected, "{out}");
    }
    let (code, out) = human(p, &["history", "x", "-n", "3"]);
    assert_eq!(code, 0);
    let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} missing: {out}"));
    assert!(at("reading 25") < at("reading 24") && at("reading 24") < at("reading 23"));
    assert!(!out.contains("reading 22"), "{out}");
}
