use crate::common;
use crate::helpers::drift_behaviors::*;
use common::lock;

#[test]
fn lock_refuses_boundary_change_during_drill() {
    let command = if cfg!(windows) {
        // cmd, not PowerShell: drills have 5 seconds, and PowerShell can take longer to start.
        "[\"cmd\", \"/C\", \"echo hi> .oughta\\\\rigs\\\\x\\\\touched.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo hi > .oughta/rigs/x/touched.txt\"]"
    };
    let dir = project_x(&drill_command_rig(command));
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let (code, out) = lock(p, &[]);
    assert!(p.join(".oughta/rigs/x/touched.txt").exists(), "{out}");
    assert_eq!(code, 1, "{out}");
    assert_eq!(
        out,
        "✗ not locked: the spec, the lock or a rig changed while drill cases ran (a drill probe must only look). Nothing was locked\n"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
}
