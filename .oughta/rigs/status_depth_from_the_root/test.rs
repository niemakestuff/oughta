use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;
use serde_json::Value;

#[test]
fn status_depth_from_the_root() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/other.yaml",
        "intent: Other.\ngroup:\n  intent: Group.\n  three:\n    intent: Third.\n    checked: always\n",
    );
    let names = |args: &[&str]| -> Vec<String> {
        let (code, out, err) = cmd(p, &[&["status", "--format", "json"], args].concat());
        assert_eq!(code, 0, "{err}");
        let v: Value = serde_json::from_str(&out).unwrap();
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(names(&["--depth", "1"]), ["other", "top"]);
    assert_eq!(
        names(&["--depth", "2"]),
        ["other", "group", "top", "one", "two"]
    );
    assert_eq!(names(&["top", "--depth", "0"]), ["top"]);
    assert_eq!(names(&["other", "--depth", "1"]), ["other", "group"]);
}
