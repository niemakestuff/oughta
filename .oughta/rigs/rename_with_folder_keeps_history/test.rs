use crate::common;
use crate::helpers::drift_states::*;
use common::{lock, oughta, read, status_json, write};
use serde_json::json;

#[test]
fn rename_with_folder_keeps_history() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    std::fs::rename(p.join(".oughta/rigs/two"), p.join(".oughta/rigs/deux")).unwrap();
    let s = status_json(p);
    assert_eq!(s["deux"]["drift"], "MISSING");
    assert_eq!(s["<orphans>"], json!(["two"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("deux: Second thing.") && out.contains("Removed:\n    two"),
        "{out}"
    );
    let text = read(p, ".oughta/oughta.lock");
    assert!(
        text.contains("  deux:") && !text.contains("  two:"),
        "{text}"
    );
    assert_eq!(readings(p, "deux"), 1, "history moved with the folder");
    oughta(p).arg("run").assert().success();
    assert_eq!(readings(p, "deux"), 2);
}
