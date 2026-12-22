use crate::common;
use crate::helpers::state::*;
use common::{human, json, read, write};
use std::path::Path;

const HISTORY: &str = ".oughta/rigs/x/state/history.jsonl";
const LAST: &str = ".oughta/rigs/x/state/last.json";

fn verdicts(p: &Path) -> Vec<String> {
    let (code, v) = json(p, &["history"]);
    assert_eq!(code, 0, "{v}");
    v["history"][0]["readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["verdict"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn history_append_reads_nothing() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    // last.json records history.jsonl's length with the reading.
    let length = || json_file(p, LAST)["history_length"].as_u64();
    assert_eq!(length(), Some(read(p, HISTORY).len() as u64));
    // The length matches: the next line follows without an extra newline.
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let text = read(p, HISTORY);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(text.ends_with('\n') && !text.contains("\n\n"), "{text}");
    assert_eq!(length(), Some(text.len() as u64));
    // Cut by hand inside the last line: the next reading starts on a line of its own.
    write(p, HISTORY, &text[..text.len() - 10]);
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let (_, out) = human(p, &["history"]);
    assert!(out.contains("skipped unreadable line 2 "), "{out}");
    assert_eq!(verdicts(p), ["PASS", "PASS"]);
    // Edited by hand to another length, ending in a newline: the new line is whole.
    let text = read(p, HISTORY);
    let kept = text.lines().last().unwrap();
    write(p, HISTORY, &format!("{kept}\n"));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let (_, out) = human(p, &["history"]);
    assert!(!out.contains("skipped"), "{out}");
    assert_eq!(verdicts(p), ["PASS", "FAIL"]);
    assert_eq!(length(), Some(read(p, HISTORY).len() as u64));
    // A last.json without the length is unreadable: the next reading starts on a line of its own,
    // which adds at most a blank line.
    let drop_length = || {
        let mut last = json_file(p, LAST);
        last.as_object_mut().unwrap().remove("history_length");
        write(p, LAST, &serde_json::to_string_pretty(&last).unwrap());
    };
    drop_length();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let text = read(p, HISTORY);
    assert_eq!(verdicts(p), ["PASS", "FAIL", "PASS"]);
    assert_eq!(length(), Some(text.len() as u64));
    drop_length();
    write(p, HISTORY, &format!("{text}{}", &text[..40]));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    assert_eq!(verdicts(p), ["PASS", "FAIL", "PASS", "FAIL"]);
}
