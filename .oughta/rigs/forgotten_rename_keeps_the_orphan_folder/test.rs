use crate::common;
use crate::helpers::drift_states::*;
use common::{lock, oughta, status_json, write};
use serde_json::json;

#[test]
fn forgotten_rename_keeps_the_orphan_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    let s = status_json(p);
    assert_eq!(s["deux"]["drift"], "MISSING");
    assert_eq!(s["deux"]["rig_exists"], false);
    assert_eq!(s["<orphans>"], json!(["two"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("did you rename two to deux? rename the rig folder"),
        "{out}"
    );
    assert_eq!(readings(p, "two"), 1, "history kept");
    // Once the folder is renamed, the lock goes through.
    std::fs::rename(p.join(".oughta/rigs/two"), p.join(".oughta/rigs/deux")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(readings(p, "deux"), 1);
}

#[test]
fn renamed_rig_folder_keeps_the_orphan_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // The folder renamed, not the key: the locked ought has no rig folder.
    std::fs::rename(p.join(".oughta/rigs/two"), p.join(".oughta/rigs/deux")).unwrap();
    let s = status_json(p);
    assert_eq!(s["two"]["drift"], "BROKEN");
    assert_eq!(s["<orphans>"], json!(["deux"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("did you rename deux to two? rename the rig folder"),
        "{out}"
    );
    assert_eq!(readings(p, "deux"), 1, "history kept");
    std::fs::rename(p.join(".oughta/rigs/deux"), p.join(".oughta/rigs/two")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(readings(p, "two"), 1);
}
