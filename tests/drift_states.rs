//! Drift statuses, their precedence, WIP and renames.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/drift_states.rs"]
mod helpers;

use helpers::*;

use common::{lock, oughta, status_json, write};
use serde_json::json;

#[test]
fn state_left_behind_is_no_rig_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // A commit renames one to uno, with its folder, and deletes two; a teammate's pull removes
    // the tracked files and leaves each git-ignored state/ behind. An empty folder isn't tracked
    // either.
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/uno")).unwrap();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  checked: always\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(p, ".oughta/rigs/one/state/history.jsonl", "{}\n");
    write(p, ".oughta/rigs/two/state/history.jsonl", "{}\n");
    std::fs::create_dir_all(p.join(".oughta/rigs/empty")).unwrap();
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!([]));
    let text = status_text(p);
    assert!(!text.contains("ORPHAN"), "{text}");
    oughta(p).arg("run").assert().success();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("orphan"), "{out}");
    // An ought with only state/ is MISSING with no rig, or BROKEN for its missing folder once
    // locked, as on a fresh clone.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  checked: always\none:\n  intent: Again.\n  checked: always\n",
    );
    std::fs::remove_file(p.join(".oughta/rigs/uno/rig.star")).unwrap();
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert_eq!(s["one"]["rig_exists"], false);
    assert_eq!(s["uno"]["drift"], "BROKEN");
    let line = line_of(&status_text(p), "uno");
    assert!(
        line.contains("it's locked, but its rig folder .oughta/rigs/uno/ is missing"),
        "{line}"
    );
    let (code, rows) = run(p, &[]);
    assert_eq!(code, 1);
    assert!(
        rows["one"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("it has no rig yet")),
        "{}",
        rows["one"]
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: one — no rig yet"), "{out}");
}
