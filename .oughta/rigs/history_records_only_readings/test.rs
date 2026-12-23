use crate::common;
use crate::helpers::state::*;
use common::{human, read};
use serde_json::Value;

#[test]
fn history_records_only_readings() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let lines = history(p);
    assert_eq!(lines.len(), 1);
    let keys: Vec<&str> = lines[0]
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "verdict",
            "reason",
            "cue_ms",
            "probe_ms",
            "read_at",
            "intent_hash",
            "checked_hash",
            "rig_hash"
        ]
    );
    assert_eq!(lines[0]["verdict"], "FAIL");
    assert!(
        lines[0]["cue_ms"].is_u64() && lines[0]["probe_ms"].is_u64(),
        "{}",
        lines[0]
    );
    // A cue that says no isn't a reading: no history line, same read_at, but the cue time and
    // the store are kept.
    let path = p.join(".oughta/rigs/x/state/last.json");
    let mut last = json_file(p, ".oughta/rigs/x/state/last.json");
    last["last_cue_ms"] = Value::from(999_999);
    std::fs::write(&path, serde_json::to_string(&last).unwrap()).unwrap();
    let store_before = read(p, ".oughta/rigs/x/state/store.json");
    let output_before = read(p, ".oughta/rigs/x/state/last.output");
    let history_before = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert_eq!(run_with(p, "no", "pass"), 1);
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl"),
        history_before
    );
    // Everything in last.json but last_cue_ms stays as the reading left it, and so does last.output.
    let after = json_file(p, ".oughta/rigs/x/state/last.json");
    assert!(after["last_cue_ms"].as_u64().unwrap() < 999_999, "{after}");
    let without_cue = |v: &Value| {
        let mut v = v.clone();
        v.as_object_mut().unwrap().remove("last_cue_ms");
        v
    };
    assert_eq!(without_cue(&after), without_cue(&last));
    assert_eq!(after["verdict"], "FAIL");
    assert_eq!(read(p, ".oughta/rigs/x/state/last.output"), output_before);
    assert_ne!(read(p, ".oughta/rigs/x/state/store.json"), store_before);
    // A reading with --skip-cue has no cue time.
    assert_eq!(human(p, &["run", "--skip-cue"]).0, 0);
    let lines = history(p);
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (&lines[1]["verdict"], &lines[1]["cue_ms"]),
        (&Value::from("PASS"), &Value::Null)
    );
}
