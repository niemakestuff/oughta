use crate::common;
use crate::helpers::exit_and_output::*;
use common::{human, json};

#[test]
fn skipped_without_a_reading_fails() {
    let dir = one("when asked", SOMETIMES_RIG);
    let p = dir.path();
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("no reading under the current rig: oughta run x --skip-cue"),
        "{out}"
    );
    let (_, v) = json(p, &["run"]);
    assert_eq!(v["oughts"][0]["passing"], false, "{v}");
    assert_eq!(human(p, &["run", "--skip-cue"]).0, 0);
    // Skipped now, with a PASS that counts.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("cue skipped"), "{out}");
    // Without state there's no previous verdict again.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    assert_eq!(human(p, &["run"]).0, 1);
}
