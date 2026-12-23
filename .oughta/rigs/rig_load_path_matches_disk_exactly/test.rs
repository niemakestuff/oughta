use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, status_text, write};

#[test]
fn rig_load_path_matches_disk_exactly() {
    // On every platform, even where the file system ignores letter case or trailing dots.
    for (path, why) in [
        (
            "LIB/h.star",
            ".oughta/rigs/x/LIB/h.star doesn't exist; .oughta/rigs/x/lib/h.star does, and names must match exactly on every platform",
        ),
        (
            "lib/H.star",
            ".oughta/rigs/x/lib/H.star doesn't exist; .oughta/rigs/x/lib/h.star does, and names must match exactly on every platform",
        ),
        (
            "shared:Util.star",
            ".oughta/shared/Util.star doesn't exist; .oughta/shared/util.star does, and names must match exactly on every platform",
        ),
        (
            "rig:meta",
            ".oughta/rigs/meta/rig.star doesn't exist; .oughta/rigs/meta/Rig.star does, and names must match exactly on every platform",
        ),
        ("lib/h.star.", ".oughta/rigs/x/lib/h.star. doesn't exist"),
    ] {
        let dir = pair(
            &format!(
                "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            PASS_PROBE,
        );
        let p = dir.path();
        write(p, ".oughta/rigs/x/lib/h.star", "H = 1\n");
        write(p, ".oughta/shared/util.star", "H = 1\n");
        std::fs::remove_file(p.join(".oughta/rigs/meta/rig.star")).unwrap();
        write(p, ".oughta/rigs/meta/Rig.star", "H = 1\n");
        let text = status_text(p);
        assert_eq!(drift_of(p, "x"), "BROKEN", "{path}: {text}");
        assert!(text.contains(why), "{path}: {text}");
        // A trailing dot gets no "does, and names must match" for the name without it.
        let line = text.lines().find(|l| l.contains(why)).unwrap();
        if path.ends_with('.') {
            assert!(!line.contains("names must match exactly"), "{path}: {text}");
        }
    }
}
