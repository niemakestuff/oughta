//! Drift statuses, their precedence, WIP and renames.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/drift_states.rs"]
mod helpers;

use helpers::*;

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use serde_json::json;

#[test]
fn stale_names_what_changed() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: Top.\none:\n  intent: First thing.\n  when: every hour\n";
    write(p, "oughts/top.yaml", spec);
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    for (from, to, what, needs) in [
        ("First", "Changed", "intent changed", json!(["probe"])),
        ("hour", "day", "when changed", json!(["cue"])),
        (
            "First thing.\n  when: every hour",
            "New.\n  when: every day",
            "intent and when changed",
            json!(["cue", "probe"]),
        ),
    ] {
        write(p, "oughts/top.yaml", &spec.replace(from, to));
        let s = status_json(p);
        assert_eq!(s["one"]["drift"], "STALE");
        assert_eq!(s["one"]["needs"], needs, "{what}");
        let line = line_of(&status_text(p), "one");
        assert!(line.contains(&format!("{what} since lock")), "{line}");
        let out = oughta(p).arg("run").output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(&format!("its {what} since it was locked")),
            "{text}"
        );
    }
}

#[test]
fn orphans_removed_by_full_lock() {
    let dir = locked_project();
    let p = dir.path();
    // `two` leaves the spec (lock entry and folder), a stray folder has a file and a state/,
    // and a folder is named after an abstract ought.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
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
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\n  wip: true\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/one/"),
        "{out}"
    );
    assert!(!p.join(".oughta/rigs/one").exists());
}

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
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\n",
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
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\none:\n  intent: Again.\n  when: always\n",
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

#[test]
fn wip_still_locked_counts_until_deactivated() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    // Still locked: not read, and it counts as not passing.
    let (code, rows) = run(p, &[]);
    assert_eq!(code, 1);
    assert_eq!(rows["one"]["drift"], "WIP");
    assert_eq!(rows["one"]["code"], "E0202");
    assert_eq!(readings(p, "one"), 1);
    // `oughta lock` removes the entry and tells the human it's deactivated.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated (marked WIP, no longer checked):\n    one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("  one:"));
    assert_eq!(run(p, &[]).0, 0, "no longer counts");
    // Rig and state are kept; removing wip makes it MISSING until locked again.
    assert!(p.join(".oughta/rigs/one/rig.star").is_file());
    assert_eq!(readings(p, "one"), 1);
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "one"), "OK");
}
