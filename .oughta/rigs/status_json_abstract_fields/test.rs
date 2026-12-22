use crate::common;
use crate::helpers::workflow::*;
use common::{oughta, write};

#[test]
fn status_json_abstract_fields() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/dir/inner.yaml",
        "intent: Inner.\nx:\n  intent: X.\n  checked: always\n  wip: true\n",
    );
    let doc = status(p, &[]);
    for (name, intent) in [("top", "top"), ("dir", ""), ("inner", "Inner.")] {
        let e = entry(&doc, name);
        let mut fields = vec!["name", "kind", "parent", "verdict", "intent"];
        if name == "top" {
            fields.push("detail");
        }
        assert_eq!(keys(&e), fields, "{e}");
        assert_eq!(
            (e["kind"].as_str(), e["intent"].as_str()),
            (Some("abstract"), Some(intent))
        );
    }
    assert_eq!(entry(&doc, "top")["verdict"], "UNKNOWN", "not read yet");
    assert_eq!(entry(&doc, "top")["detail"], "2 oughts not read yet");
    oughta(p).arg("run").assert().success();
    let top = entry(&status(p, &[]), "top");
    assert_eq!(top["verdict"], "PASS", "derived");
    assert!(top.get("detail").is_none(), "{top}");
}
