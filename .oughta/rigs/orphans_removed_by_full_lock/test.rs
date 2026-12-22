use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, lock, oughta, read, status_json, write};
use serde_json::json;

#[test]
fn orphans_are_removed_by_lock_with_no_targets() {
    let dir = crate::helpers::drift::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\none:\n  intent: First thing.\n  checked: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["<orphans>"], serde_json::json!(["two"]));
    let human = oughta(p).arg("status").output().unwrap();
    assert!(String::from_utf8_lossy(&human.stdout).contains("! ORPHAN   two"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0);
    assert!(
        read(p, ".oughta/oughta.lock").contains("two:"),
        "targets given: orphans stay: {out}"
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Removed:\n    two"), "{out}");
    assert!(!p.join(".oughta/rigs/two").exists());
    assert!(!read(p, ".oughta/oughta.lock").contains("two:"));
}

#[test]
fn orphans_removed_by_full_lock() {
    let dir = crate::helpers::drift_states::locked_project();
    let p = dir.path();
    // `two` leaves the spec (lock entry and folder), a stray folder has a file and a state/,
    // and a folder is named after an abstract ought.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/stray/notes.txt", "stray\n");
    write(p, ".oughta/rigs/stray/state/history.jsonl", "{}\n");
    write(p, ".oughta/rigs/top/rig.star", PASSING_RIG);
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!(["stray", "top", "two"]));
    let text = status_text(p);
    for name in ["stray", "top", "two"] {
        assert!(
            text.lines()
                .any(|l| l.contains("ORPHAN") && l.split_whitespace().any(|w| w == name)),
            "{name}: {text}"
        );
    }
    // Locking named oughts leaves orphans alone.
    assert_eq!(lock(p, &["one"]).0, 0);
    assert!(read(p, ".oughta/oughta.lock").contains("  two:"));
    assert!(p.join(".oughta/rigs/stray").is_dir());
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!read(p, ".oughta/oughta.lock").contains("  two:"));
    for name in ["stray", "top", "two"] {
        assert!(
            !p.join(".oughta/rigs").join(name).exists(),
            "{name} kept: {out}"
        );
    }
    assert_eq!(status_json(p)["<orphans>"], json!([]));
    // A renamed WIP ought isn't MISSING, so nothing keeps its old folder: the lock deletes it.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  checked: always\n  wip: true\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/one/"),
        "{out}"
    );
    assert!(!p.join(".oughta/rigs/one").exists());
}
