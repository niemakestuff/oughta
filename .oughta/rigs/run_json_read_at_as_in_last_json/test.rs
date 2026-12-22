use crate::common;
use crate::helpers::run_behaviors::*;
use serde_json::Value;

#[test]
fn run_json_read_at_as_in_last_json() {
    let dir = project(
        &spec(&[("n", "when asked")], ""),
        &[("n", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 0);
    let last: Value =
        serde_json::from_str(&common::read(p, ".oughta/rigs/n/state/last.json")).unwrap();
    let stored = last["read_at"].as_str().unwrap();
    assert!(stored.ends_with('Z'), "{stored}");
    let (_, v) = json(p, &["run"]);
    assert_eq!(row(&v, "n")["result"], "skipped");
    assert_eq!(row(&v, "n")["read_at"], stored, "{v}");
    // Busy: the same time.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/n/state/.guard"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run"]);
    assert_eq!(row(&v, "n")["result"], "busy");
    assert_eq!(row(&v, "n")["read_at"], stored, "{v}");
    held.unlock().unwrap();
}
