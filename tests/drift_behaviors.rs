//! Drift messages, `status` details, `oughta lock` output, `history` output and state files.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/drift_behaviors.rs"]
mod helpers;

use helpers::*;

use common::{PASSING_RIG, drift_of, lock, write};

// Drift messages.

// What `status` says.

// What `oughta lock` prints.

#[test]
fn lock_orphan_folder_lines() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/two/\n"),
        "{out}"
    );

    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &format!(
            "{}drei:\n  intent: Third.\n  when: always\n",
            SPEC.replace("two:", "deux:")
        ),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("! kept orphan rig folder .oughta/rigs/two/: did you rename two to deux or drei? rename the rig folder\n"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/rig.star").exists());
}

#[test]
fn e0701_lock_refused_while_runs_hold_the_project_lock() {
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock_shared().unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
    drop(held);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "x"), "OK");
    // While another `oughta lock` holds it, what's on disk isn't what that one will leave: read
    // before taking the project lock, it would be written back over that one's lock.
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock().unwrap();
    std::fs::write(p.join(".oughta/oughta.lock"), "version: 1\nextra: 1\n").unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
}

// What `oughta history` prints.

// State files.
