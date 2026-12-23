use crate::common;
use crate::helpers::workflow::*;
use common::write;
use serde_json::{Value, json};

#[test]
fn status_json_flat_tree_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\nb:\n  intent: B.\n  c:\n    intent: C.\n    checked: always\nd:\n  intent: D.\n  checked: always\n",
    );
    write(p, "oughts/e/f.yaml", "intent: F.\nchecked: always\n");
    let doc = status(p, &[]);
    let list = doc["oughts"].as_array().unwrap();
    let names: Vec<&str> = list.iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["a", "b", "c", "d", "e", "f"]);
    let parents: Vec<Value> = list.iter().map(|e| e["parent"].clone()).collect();
    assert_eq!(
        parents,
        [
            json!(null),
            json!("a"),
            json!("b"),
            json!("a"),
            json!(null),
            json!("e")
        ]
    );
    let kinds: Vec<&str> = list.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        [
            "abstract", "abstract", "concrete", "concrete", "abstract", "concrete"
        ]
    );
    for e in list {
        assert!(e["oughts"].is_null(), "flat, no nesting: {e}");
        assert_eq!(keys(e)[..3], ["name", "kind", "parent"], "{e}");
    }
}
