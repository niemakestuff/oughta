use crate::common;
use crate::helpers::state::*;
use common::{human, json, read, write};

#[test]
fn history_cut_line_loses_only_itself() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    // A crash cut the last line short: no newline at the end.
    let rel = ".oughta/rigs/x/state/history.jsonl";
    let text = read(p, rel);
    write(p, rel, &format!("{text}{}", &text[..40]));
    assert_eq!(run_with(p, "yes", "fail"), 1);
    let (code, out) = human(p, &["history"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("skipped unreadable line 2 "), "{out}");
    assert!(out.contains("FAIL"), "{out}");
    let (_, v) = json(p, &["history"]);
    let verdicts: Vec<&str> = v["history"][0]["readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["verdict"].as_str().unwrap())
        .collect();
    assert_eq!(verdicts, ["PASS", "FAIL"]);
}
