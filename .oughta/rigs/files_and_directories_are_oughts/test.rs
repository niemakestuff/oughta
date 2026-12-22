use crate::common;
use common::{status_json, write};
use serde_json::Value;

#[test]
fn files_and_directories_are_oughts() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/code.yaml", "intent: Code.\nchecked: always\n");
    write(
        p,
        "oughts/machines/backups.yaml",
        "intent: Backups.\nnightly:\n  intent: Nightly.\n  deep:\n    intent: Deep.\n    deeper:\n      intent: Deeper.\n      checked: always\n",
    );
    let s = status_json(p);
    let check = |name: &str, kind: &str, parent: Value, intent: &str| {
        assert_eq!(s[name]["kind"], kind, "{name}");
        assert_eq!(s[name]["parent"], parent, "{name}");
        assert_eq!(s[name]["intent"], intent, "{name}");
    };
    check("code", "concrete", Value::Null, "Code.");
    check("machines", "abstract", Value::Null, "");
    check("backups", "abstract", "machines".into(), "Backups.");
    check("nightly", "abstract", "backups".into(), "Nightly.");
    check("deep", "abstract", "nightly".into(), "Deep.");
    check("deeper", "concrete", "deep".into(), "Deeper.");
    assert!(!s.contains_key("oughts"), "the root isn't an ought");
    assert_eq!(s.len(), 7, "six oughts and the orphan list: {s:?}");
}
