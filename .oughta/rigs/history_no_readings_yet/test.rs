use crate::common;
use crate::helpers::drift_behaviors::*;
use common::PASSING_RIG;

#[test]
fn history_no_readings_yet() {
    let dir = project_x(PASSING_RIG);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    assert_eq!(out, "no readings yet\n");
}
