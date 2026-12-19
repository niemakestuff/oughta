use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, status_text, unlocked, write};

#[test]
fn rig_load_paths_forward_slashes() {
    for path in ["lib\\\\h.star", "shared:"] {
        let dir = unlocked(
            "always",
            &format!(
                "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
            ),
        );
        let p = dir.path();
        write(p, ".oughta/rigs/x/lib/h.star", "H = 1\n");
        let text = status_text(p);
        assert_eq!(drift_of(p, "x"), "BROKEN", "{path}: {text}");
        assert!(
            text.contains(
                "paths are relative to the rig folder (or shared:), without `..` or absolute paths"
            ),
            "{path}: {text}"
        );
    }
}
