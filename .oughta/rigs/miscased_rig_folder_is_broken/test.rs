use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, drift_of, lock, status_json, write};
use serde_json::json;

#[test]
fn miscased_rig_folder_is_broken() {
    let dir = locked_project();
    let p = dir.path();
    // A folder named in another case: the same folder on Windows and macOS, another on Linux.
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/One")).unwrap();
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third thing.\n  checked: always\n"),
    );
    write(p, ".oughta/rigs/THREE/rig.star", PASSING_RIG);
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!([]));
    for (name, folder) in [("one", "One"), ("three", "THREE")] {
        assert_eq!(s[name]["drift"], "BROKEN", "{name}");
        assert_eq!(s[name]["rig_exists"], true, "{name}");
        let line = line_of(&status_text(p), name);
        assert!(
            line.contains(&format!(
                "its rig folder is .oughta/rigs/{folder}/: rename it to .oughta/rigs/{name}/"
            )),
            "{line}"
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(p.join(".oughta/rigs/One/rig.star").is_file(), "{out}");
    assert!(p.join(".oughta/rigs/THREE/rig.star").is_file(), "{out}");
    assert!(!out.contains("removed"), "{out}");
    // Renamed back, all is well again.
    std::fs::rename(p.join(".oughta/rigs/One"), p.join(".oughta/rigs/one")).unwrap();
    assert_eq!(drift_of(p, "one"), "OK");
}
