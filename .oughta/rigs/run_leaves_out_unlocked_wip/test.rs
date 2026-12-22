use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, names};

#[test]
fn run_leaves_out_unlocked_wip() {
    let dir = project(
        "intent: t\ng:\n  intent: G.\n  a:\n    intent: A.\n    checked: always\n  w:\n    intent: W.\n    checked: always\n    wip: true\n",
        &[("a", PASSING_RIG), ("w", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        assert_eq!(names(&json(p, &[command]).1), ["a"], "{command}");
        assert_eq!(names(&json(p, &[command, "g"]).1), ["a"], "{command} g");
        let (_, v) = json(p, &[command, "w"]);
        assert_eq!(names(&v), ["w"], "{command} w");
        assert_eq!(row(&v, "w")["drift"], "WIP");
    }
}
