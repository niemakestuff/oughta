use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::write;

#[test]
fn history_grouped_by_ought() {
    let dir = locked_project();
    let p = dir.path();
    for _ in 0..2 {
        let (code, out, err) = run(p, &["run"]);
        assert_eq!(code, 0, "{out}{err}");
    }
    // Interleave the times: a later reading of `one` only.
    let (code, out, err) = run(p, &["run", "one"]);
    assert_eq!(code, 0, "{out}{err}");
    let (_, text, _) = run(p, &["history"]);
    let order: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(order, ["one", "one", "one", "two", "two"], "{text}");
    let (_, text, _) = run(p, &["history", "two", "one"]);
    let order: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(order, ["one", "one", "one", "two", "two"], "{text}");
    // Within each ought, newest first: readings with interleaved times and distinct verdicts.
    let line = |verdict: &str, hour: u32| {
        format!(
            "{{\"verdict\":\"{verdict}\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":1,\"read_at\":\"2026-01-01T0{hour}:00:00Z\",\"intent_hash\":\"sha256:i\",\"checked_hash\":\"sha256:w\",\"rig_hash\":\"sha256:r\"}}\n"
        )
    };
    write(
        p,
        ".oughta/rigs/one/state/history.jsonl",
        &[line("PASS", 1), line("FAIL", 3), line("UNKNOWN", 5)].concat(),
    );
    write(
        p,
        ".oughta/rigs/two/state/history.jsonl",
        &[line("ERROR", 2), line("PASS", 4)].concat(),
    );
    let (_, text, _) = run(p, &["history"]);
    let order: Vec<(&str, &str)> = text
        .lines()
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            (words[2], words[1])
        })
        .collect();
    assert_eq!(
        order,
        [
            ("one", "UNKNOWN"),
            ("one", "FAIL"),
            ("one", "PASS"),
            ("two", "PASS"),
            ("two", "ERROR")
        ],
        "{text}"
    );
}
