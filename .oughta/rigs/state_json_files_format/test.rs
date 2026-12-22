use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, read};
use serde_json::Value;

#[test]
fn state_json_files_format() {
    let rig = "def probe(ctx: ProbeContext[str]) -> Verdict:\n    ctx.write_store(\"kept\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_x(rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 0);
    for f in ["last.json", "store.json"] {
        let text = read(p, &format!(".oughta/rigs/x/state/{f}"));
        assert!(
            text.starts_with("{\n  \"") && text.ends_with("\n}\n"),
            "{f}: {text}"
        );
    }
    let store: Value = serde_json::from_str(&read(p, ".oughta/rigs/x/state/store.json")).unwrap();
    let keys: Vec<&String> = store.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        ["intent_hash", "checked_hash", "rig_hash", "stored_value"]
    );
    assert_eq!(store["stored_value"], "kept");
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert!(history.ends_with('\n'));
    let lines: Vec<&str> = history.lines().collect();
    assert_eq!(lines.len(), 2, "{history}");
    for l in lines {
        assert!(serde_json::from_str::<Value>(l).unwrap().is_object(), "{l}");
    }
}
