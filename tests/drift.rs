#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/drift.rs"]
mod helpers;

use helpers::*;

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use std::path::Path;

#[test]
fn stale_says_what_changed() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing, changed."),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "STALE");
    assert_eq!(s["one"]["needs"], serde_json::json!(["probe"]));
    // Changing when: a rig with a cue, then a new when.
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replacen("when: always", "when: hourly", 1),
    );
    lock(p, &["one"]);
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replacen("when: always", "when: every two hours", 1),
    );
    assert_eq!(status_json(p)["one"]["needs"], serde_json::json!(["cue"]));
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, "oughts/top.yaml", SPEC);
    lock(p, &["one"]);
    // Reformatting the prose changes nothing.
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", ">\n    First\n    thing."),
    );
    assert_eq!(drift_of(p, "one"), "OK");
    // Toggling wip on and off never makes an ought stale.
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: false"),
    );
    assert_eq!(drift_of(p, "one"), "OK");
}

#[test]
fn wip_with_a_lock_entry_until_lock_deactivates_it() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "WIP");
    let human = oughta(p).arg("status").output().unwrap();
    assert!(String::from_utf8_lossy(&human.stdout).contains("still locked: run oughta lock"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated") && out.contains("one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("one:"));
    assert!(p.join(".oughta/rigs/one/rig.star").exists(), "rig kept");
    // Removing wip: MISSING until locked again.
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
}

#[test]
fn orphans_are_removed_by_lock_with_no_targets() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\none:\n  intent: First thing.\n  when: always\n",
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
fn forgotten_rig_folder_rename_keeps_history() {
    let dir = locked_project();
    let p = dir.path();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    write(p, ".oughta/rigs/two/state/history.jsonl", "{}\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1);
    assert!(
        out.contains("did you rename two to deux? rename the rig folder"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/state/history.jsonl").exists());
}

#[test]
fn g14_damaged_lock_refused_old_lock_read() {
    let dir = locked_project();
    let p = dir.path();
    let good = read(p, ".oughta/oughta.lock");
    for (text, code) in [
        (
            format!("<<<<<<< HEAD\n{good}=======\n{good}>>>>>>> other\n"),
            "E0501",
        ),
        ("version: 1\noughts: {}\nextra: true\n".to_string(), "E0502"),
        (good.replacen("sha256:", "sha256:zz", 1), "E0502"),
        ("version: 2\noughts: {}\n".to_string(), "E0503"),
    ] {
        write(p, ".oughta/oughta.lock", &text);
        let out = oughta(p).arg("status").output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with(code));
        let out = oughta(p).args(["init"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "init checks the lock too");
    }
    // Every released lock version stays readable; one older than the current version shows
    // every ought it holds MODIFIED, so an older fixture holds this project's hashes. (Version 1
    // is the only one so far; the rule itself is shown by
    // drift::tests::g14_older_lock_makes_every_ought_modified.)
    let version = |text: &str| -> u32 {
        text.lines().next().unwrap()["version: ".len()..]
            .trim()
            .parse()
            .unwrap()
    };
    let current = version(&good);
    for entry in std::fs::read_dir(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".oughta/shared/rust/fixtures/locks"),
    )
    .unwrap()
    {
        let fixture = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        write(p, ".oughta/oughta.lock", &fixture);
        oughta(p).arg("status").assert().success();
        assert!(version(&fixture) <= current);
        if version(&fixture) < current {
            let s = status_json(p);
            for name in ["one", "two"] {
                if fixture.contains(&format!("\n  {name}:\n")) {
                    assert_eq!(s[name]["drift"], "MODIFIED", "{name}");
                }
            }
        }
    }
}
