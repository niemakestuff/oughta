use crate::common;
use crate::helpers::drift_states::*;
use common::{lock, oughta, read, status_json};
use serde_json::json;

#[test]
fn lock_keeps_rig_folders_without_oughts_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    std::fs::remove_dir_all(p.join("oughts")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    for name in ["one", "two"] {
        assert!(
            out.contains(&format!(
                "! kept orphan rig folder .oughta/rigs/{name}/: oughts/ doesn't exist; restore it, or create it empty to delete the folder\n"
            )),
            "{out}"
        );
        assert!(p.join(".oughta/rigs").join(name).join("rig.star").is_file());
        assert_eq!(readings(p, name), 1, "{name}: history kept");
    }
    assert!(!read(p, ".oughta/oughta.lock").contains("one:"));
    assert_eq!(status_json(p)["<orphans>"], json!(["one", "two"]));
    // An empty oughts/ is an empty spec: the folders go.
    std::fs::create_dir(p.join("oughts")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    for name in ["one", "two"] {
        assert!(
            out.contains(&format!(
                "- removed orphan rig folder .oughta/rigs/{name}/\n"
            )),
            "{out}"
        );
        assert!(!p.join(".oughta/rigs").join(name).exists());
    }
}
