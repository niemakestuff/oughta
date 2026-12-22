use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, locked_one_and_two};

#[test]
fn history_no_readings_yet() {
    let dir = project_x(PASSING_RIG);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    assert_eq!(out, "no readings yet\n");
}

#[test]
fn history_leaves_out_oughts_with_no_readings() {
    let dir = locked_one_and_two(
        "intent: t

one:
  intent: One.
  checked: always

two:
  intent: Two.
  checked: always
",
    );
    let p = dir.path();
    let (code, _, _) = cmd(p, &["run", "one"]);
    assert_eq!(code, 0);
    let (code, out, _) = cmd(p, &["history", "one", "two"]);
    assert_eq!(code, 0);
    assert!(out.contains("one"), "{out}");
    assert!(!out.contains("two"), "{out}");
    assert!(!out.contains("no readings yet"), "{out}");
}
