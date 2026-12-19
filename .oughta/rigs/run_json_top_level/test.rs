use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, names, oughta};
use serde_json::Value;

#[test]
fn run_json_top_level() {
    let dir = project(
        &spec(&[("y", "always"), ("x", "always")], ""),
        &[("y", &fail_rig("bad")), ("x", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        let out = oughta(p)
            .args([command, "--format", "json"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.starts_with("{\n  \"oughts\": [\n"), "indented: {text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(keys(&v), ["oughts", "summary", "exit_code"]);
        assert_eq!(names(&v), ["y", "x"]);
        assert_eq!(v["exit_code"], out.status.code().unwrap());
        assert_eq!(v["exit_code"], 1);
        let summary = v["summary"].as_str().unwrap();
        assert!(
            summary.starts_with("1 failed, 1 passed · ") && summary.ends_with("s total"),
            "{summary}"
        );
    }
    let (code, v) = json(p, &["run", "x"]);
    assert_eq!((code, v["exit_code"].as_i64()), (0, Some(0)));
}
