use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{PASSING_RIG, lock, write};
use std::path::Path;

/// The NAME of each history line, in order.
fn names_in(p: &Path, args: &[&str]) -> Vec<String> {
    let (code, text, err) = run(p, args);
    assert_eq!(code, 0, "{text}{err}");
    text.lines()
        .map(|l| l.split_whitespace().nth(2).unwrap().to_string())
        .collect()
}

#[test]
fn history_grouped_by_ought() {
    // zeta comes before alpha in the spec: spec order isn't name order.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nzeta:\n  intent: Z.\n  checked: always\nalpha:\n  intent: A.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/zeta/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/alpha/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    for _ in 0..2 {
        let (code, out, err) = run(p, &["run"]);
        assert_eq!(code, 0, "{out}{err}");
    }
    // Interleave the times: a later reading of `alpha` only.
    let (code, out, err) = run(p, &["run", "alpha"]);
    assert_eq!(code, 0, "{out}{err}");
    let expected = ["zeta", "zeta", "alpha", "alpha", "alpha"];
    for args in [
        &["history"][..],
        &["history", "alpha", "zeta"],
        &["history", "zeta", "alpha"],
    ] {
        assert_eq!(names_in(p, args), expected, "{args:?}");
    }
    // Within each ought, newest first: readings with interleaved times and distinct verdicts.
    let line = |verdict: &str, hour: u32| {
        format!(
            "{{\"verdict\":\"{verdict}\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":1,\"read_at\":\"2026-01-01T0{hour}:00:00Z\",\"intent_hash\":\"sha256:i\",\"checked_hash\":\"sha256:w\",\"rig_hash\":\"sha256:r\"}}\n"
        )
    };
    write(
        p,
        ".oughta/rigs/zeta/state/history.jsonl",
        &[line("PASS", 1), line("FAIL", 3), line("UNKNOWN", 5)].concat(),
    );
    write(
        p,
        ".oughta/rigs/alpha/state/history.jsonl",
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
            ("zeta", "UNKNOWN"),
            ("zeta", "FAIL"),
            ("zeta", "PASS"),
            ("alpha", "PASS"),
            ("alpha", "ERROR")
        ],
        "{text}"
    );
}
