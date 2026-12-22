use crate::common;
use common::{PASSING_RIG, json, lock, names, read, write};

#[test]
fn targets_select_oughts_by_name() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/arch.yaml",
        "intent: a\nlayers:\n  intent: l\n  one:\n    intent: One.\n    checked: always\n  two:\n    intent: Two.\n    checked: always\nthree:\n  intent: Three.\n  checked: always\n",
    );
    write(
        p,
        "oughts/app/behavior.yaml",
        "intent: b\nfour:\n  intent: Four.\n  checked: always\n",
    );
    write(
        p,
        "oughts/other.yaml",
        "intent: o\nfive:\n  intent: Five.\n  checked: always\n",
    );
    for name in ["one", "two", "three", "four", "five"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    for (targets, expected) in [
        (&["one"][..], &["one"][..]),
        (&["layers"][..], &["one", "two"][..]),
        (&["arch"][..], &["one", "two", "three"][..]),
        (&["app"][..], &["one", "two", "three", "four"][..]),
        (&["layers", "five"][..], &["one", "two", "five"][..]),
        (&[][..], &["one", "two", "three", "four", "five"][..]),
    ] {
        for command in ["run", "drill"] {
            let mut args = vec![command];
            args.extend(targets);
            let (code, v) = json(p, &args);
            assert_eq!(code, 0, "{args:?}: {v}");
            assert_eq!(names(&v), expected, "{args:?}");
        }
        // status: the concrete oughts it shows.
        let (code, v) = json(p, &[&["status"], targets].concat());
        assert_eq!(code, 0, "status {targets:?}: {v}");
        let shown: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["kind"] == "concrete")
            .map(|o| o["name"].as_str().unwrap())
            .collect();
        assert_eq!(shown, expected, "status {targets:?}");
        // history: the oughts it lists.
        let (code, v) = json(p, &[&["history"], targets].concat());
        assert_eq!(code, 0, "history {targets:?}: {v}");
        let listed: Vec<&str> = v["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["name"].as_str().unwrap())
            .collect();
        assert_eq!(listed, expected, "history {targets:?}");
        // lock: with every rig edited, the oughts it locks.
        for name in ["one", "two", "three", "four", "five"] {
            let rig = format!(".oughta/rigs/{name}/rig.star");
            write(p, &rig, &format!("{}# {targets:?}\n", read(p, &rig)));
        }
        let (code, out) = lock(p, targets);
        assert_eq!(code, 0, "lock {targets:?}: {out}");
        let locked: Vec<&str> = out
            .lines()
            .filter_map(|l| l.strip_prefix("✓ locked: "))
            .collect();
        assert_eq!(locked, expected, "lock {targets:?}");
        assert_eq!(lock(p, &[]).0, 0);
    }
}
