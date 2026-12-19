use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::read;

#[test]
fn state_times_in_utc() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    let last: serde_json::Value =
        serde_json::from_str(&read(p, ".oughta/rigs/one/state/last.json")).unwrap();
    let line = read(p, ".oughta/rigs/one/state/history.jsonl");
    let history: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
    for time in [
        &last["read_at"],
        &last["last_passed_at"],
        &history["read_at"],
    ] {
        let time = time.as_str().unwrap();
        assert!(time.ends_with('Z'), "{time}");
        let t: jiff::Timestamp = time.parse().unwrap();
        assert_eq!(t.to_string(), time);
        // RFC 3339: date, T, time.
        assert_eq!(&time[4..5], "-");
        assert_eq!(&time[10..11], "T");
    }
}
