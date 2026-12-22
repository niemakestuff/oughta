use crate::common;
use common::{PASSING_RIG, human, json, lock, write};

#[test]
fn orphans_listed_last() {
    let dir = common::project();
    let p = dir.path();
    // m_gone is an orphan by its lock entry alone; the folder orphans are made out of order, and
    // all are named to sort before the spec's ought.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\nm_gone:\n  intent: M.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/m_gone/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    std::fs::remove_dir_all(p.join(".oughta/rigs/m_gone")).unwrap();
    write(p, ".oughta/rigs/w_gone/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/a_gone/rig.star", PASSING_RIG);
    for command in ["run", "drill"] {
        let (_, v) = json(p, &[command]);
        let names: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["x", "a_gone", "m_gone", "w_gone"], "{command}: {v}");
        let (_, out) = human(p, &[command]);
        let at = |name: &str| out.find(&format!(" {name}")).unwrap();
        assert!(
            at("x") < at("a_gone") && at("a_gone") < at("m_gone") && at("m_gone") < at("w_gone"),
            "{out}"
        );
        // Not listed when targets are given.
        let (_, v) = json(p, &[command, "x"]);
        assert_eq!(v["oughts"].as_array().unwrap().len(), 1, "{command} x: {v}");
    }
}
