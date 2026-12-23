use crate::common;
use crate::helpers::state::*;
use common::json;
use serde_json::Value;

#[test]
fn state_lives_in_its_rig_folder() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    assert_eq!(run_with(p, "yes", "pass"), 0);
    let mut files: Vec<String> = std::fs::read_dir(p.join(".oughta/rigs/x/state"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            ".guard",
            "history.jsonl",
            "last.json",
            "last.output",
            "store.json"
        ]
    );
    let mut rig_folder: Vec<String> = std::fs::read_dir(p.join(".oughta/rigs/x"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    rig_folder.sort();
    assert_eq!(rig_folder, ["rig.star", "state"]);
    let mut dot: Vec<String> = std::fs::read_dir(p.join(".oughta"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    dot.sort();
    assert_eq!(
        dot,
        [
            ".gitignore",
            "audits",
            "oughta.lock",
            "rigs",
            "run.guard",
            "shared"
        ]
    );
    // Safe to delete: the ought loses only its readings and its store. Its drift is unchanged,
    // and it's unread until its next reading.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    let (code, s) = json(p, &["status"]);
    assert_eq!(code, 0);
    assert_eq!(s["oughts"][1]["verdict"], Value::Null, "{s}");
    assert_eq!(s["oughts"][1]["drift"], "OK", "{s}");
    let (code, h) = json(p, &["history", "x"]);
    assert_eq!(code, 0, "{h}");
    assert_eq!(h["history"][0]["readings"], serde_json::json!([]), "{h}");
    assert_eq!(run_with(p, "no", "pass"), 1);
    // The cue counts its runs in the store, which starts again from empty.
    assert_eq!(
        json_file(p, ".oughta/rigs/x/state/store.json")["stored_value"],
        1
    );
}
