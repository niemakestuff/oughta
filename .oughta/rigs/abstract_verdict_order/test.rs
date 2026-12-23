use crate::common;
use crate::helpers::spec_tree::*;
use common::{lock, oughta, status_json, write};
use serde_json::Value;

#[test]
fn abstract_verdict_order() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: All.\n");
    let groups: [(&str, &[&str]); 5] = [
        ("g_fail", &["p1", "f1", "e1", "u1"]),
        ("g_error", &["p2", "e2", "u2"]),
        ("g_unknown", &["p3", "u3"]),
        ("g_pass", &["p4"]),
        ("g_wip", &["p5", "w5"]),
    ];
    for (group, children) in groups {
        spec.push_str(&format!("{group}:\n  intent: {group}.\n"));
        for child in children {
            spec.push_str(&format!(
                "  {child}:\n    intent: {child}.\n    checked: always\n"
            ));
            let verdict = match &child[..1] {
                "f" => "Verdict.Fail(\"no\")",
                "e" => "fail(\"crash\")",
                "u" => "Verdict.Unknown(\"unsure\")",
                _ => "Verdict.Pass",
            };
            write(
                p,
                &format!(".oughta/rigs/{child}/rig.star"),
                &verdict_rig(verdict),
            );
        }
    }
    write(p, "oughts/all.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    // w5 passes once, then becomes WIP but keeps its lock entry until `oughta lock`: its last
    // PASS doesn't count.
    oughta(p).args(["run", "w5"]).assert().success();
    assert_eq!(status_json(p)["w5"]["verdict"], "PASS");
    write(
        p,
        "oughts/all.yaml",
        &spec.replace("intent: w5.\n", "intent: w5.\n    wip: true\n"),
    );
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    // run reports concrete oughts only: derived verdicts are never counted.
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    for row in v["oughts"].as_array().unwrap() {
        assert!(!row["name"].as_str().unwrap().starts_with("g_"), "{row}");
    }
    let s = status_json(p);
    assert_eq!(s["e1"]["verdict"], "ERROR");
    for (group, expected) in [
        ("g_fail", "FAIL"),
        ("g_error", "ERROR"),
        ("g_unknown", "UNKNOWN"),
        ("g_pass", "PASS"),
        ("g_wip", "UNKNOWN"),
        ("all", "FAIL"),
    ] {
        assert_eq!(s[group]["verdict"], expected, "{group}");
    }
    // Once unlocked, the WIP ought no longer counts.
    assert_eq!(lock(p, &["w5"]).0, 0);
    assert_eq!(status_json(p)["g_wip"]["verdict"], "PASS");
    // A passing ought whose rig drifted counts as UNKNOWN.
    write(
        p,
        ".oughta/rigs/p4/rig.star",
        &format!(
            "{}# edited
",
            verdict_rig("Verdict.Pass")
        ),
    );
    assert_eq!(status_json(p)["g_pass"]["verdict"], "UNKNOWN");
}
