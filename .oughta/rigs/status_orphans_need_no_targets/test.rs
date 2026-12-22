use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;
use serde_json::{Value, json};

#[test]
fn status_orphans_need_no_targets() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    let shows = |args: &[&str]| {
        let (code, out, _) = cmd(p, &[&["status"], args].concat());
        assert_eq!(code, 0);
        let (_, j, _) = cmd(p, &[&["status"], args, &["--format", "json"]].concat());
        let j: Value = serde_json::from_str(&j).unwrap();
        let human = out.contains("! ORPHAN");
        let in_json = j["orphans"] == json!(["two"]);
        assert_eq!(human, in_json, "{out}\n{j}");
        human
    };
    assert!(shows(&[]));
    assert!(shows(&["--drift", "ORPHAN"]));
    assert!(shows(&["--drift", "MISSING,ORPHAN"]));
    assert!(!shows(&["--drift", "MISSING"]));
    assert!(!shows(&["one"]));
    assert!(!shows(&["top", "--drift", "ORPHAN"]));
}
