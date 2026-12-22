use crate::common;
use crate::helpers::state::*;
use common::{lock, read, write};
use serde_json::Value;
use std::time::Duration;

#[test]
fn last_json_records_the_last_reading() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    let keys: Vec<&str> = last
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
            "read_at",
            "last_passed_at",
            "last_cue_ms",
            "history_length",
            "intent_hash",
            "checked_hash",
            "rig_hash"
        ]
    );
    assert_eq!(
        (&last["verdict"], &last["reason"]),
        (&Value::from("PASS"), &Value::from(""))
    );
    let read_at = last["read_at"].as_str().unwrap().to_string();
    assert!(read_at.parse::<jiff::Timestamp>().is_ok(), "{read_at}");
    assert_eq!(last["last_passed_at"], read_at.as_str());
    assert!(last["last_cue_ms"].is_u64(), "{last}");
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert_eq!(last["history_length"], history.len(), "{last}");
    let taken_under =
        ["intent_hash", "checked_hash", "rig_hash"].map(|k| last[k].as_str().unwrap());
    assert_eq!(taken_under, lock_entry(p).each_ref().map(|h| h.as_str()));
    assert_eq!(
        read(p, ".oughta/rigs/x/state/last.output"),
        "looked at the subject\n"
    );
    // A failure keeps the time of the last pass.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(
        (&last["verdict"], &last["reason"]),
        (&Value::from("FAIL"), &Value::from("the subject is wrong"))
    );
    assert_ne!(last["read_at"], read_at.as_str());
    assert_eq!(last["last_passed_at"], read_at.as_str());
    // Passes under other hashes don't count.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("{RIG}# a new version\n"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(last["last_passed_at"], Value::Null, "{last}");
    assert_eq!(last["rig_hash"], lock_entry(p)[2].as_str());
    // Only when its probe ran some: the tests outside the boundary it ran.
    write(p, "test-x.sh", "exit 0\n");
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &RIG.replace(
            "    print(",
            "    ctx.run_command([\"sh\", \"test-x.sh\"])\n    print(",
        ),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let last = json_file(p, ".oughta/rigs/x/state/last.json");
    assert_eq!(
        last["outside_tests"],
        serde_json::json!(["test-x.sh"]),
        "{last}"
    );
    let keys: Vec<&str> = last
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(keys.last(), Some(&"outside_tests"), "{last}");
}
