use crate::common;
use crate::helpers::state::*;
use common::{human, json, lock, read, write};
use serde_json::Value;
use std::path::Path;

#[test]
fn previous_verdict_needs_matching_hashes() {
    let dir = one("when asked", RIG);
    let p = dir.path();
    let verdict = |p: &Path| json(p, &["status"]).1["oughts"][1]["verdict"].clone();
    // What changes: the file, and the text replaced in it.
    let changes = [
        ("intent", "oughts/t.yaml", "X.", "X, reworded."),
        ("checked", "oughts/t.yaml", "when asked", "when told"),
        (
            "rig",
            ".oughta/rigs/x/rig.star",
            "def main",
            "# changed\ndef main",
        ),
    ];
    for (what, file, from, to) in changes {
        assert_eq!(human(p, &["run", "--skip-cue"]).0, 0, "{what}");
        assert_eq!(verdict(p), "PASS", "{what}");
        assert_eq!(
            run_with(p, "no", "pass"),
            0,
            "{what}: the PASS counts while skipped"
        );
        write(p, file, &read(p, file).replace(from, to));
        let (code, out) = lock(p, &["x"]);
        assert_eq!(code, 0, "{out}");
        // Locked again, but read under other hashes: no previous verdict.
        assert_eq!(verdict(p), Value::Null, "{what}");
        assert_eq!(run_with(p, "no", "pass"), 1, "{what}");
        let (_, out) = human(p, &["run"]);
        assert!(
            out.contains("no reading under the current rig"),
            "{what}: {out}"
        );
    }
}
