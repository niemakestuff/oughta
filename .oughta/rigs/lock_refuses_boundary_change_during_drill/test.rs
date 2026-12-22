use crate::common;
use crate::helpers::drift_behaviors::*;
use common::lock;

#[test]
fn lock_refuses_boundary_change_during_drill() {
    // A rig, the spec and the lock, each changed by the drill probe.
    for touched in [
        ".oughta/rigs/x/touched.txt",
        "oughts/touched.txt",
        ".oughta/oughta.lock",
    ] {
        let command = if cfg!(windows) {
            // cmd, not PowerShell: drills have 5 seconds, and PowerShell can take longer to start.
            format!(
                "[\"cmd\", \"/C\", \"echo hi> {}\"]",
                touched.replace('/', "\\\\")
            )
        } else {
            format!("[\"sh\", \"-c\", \"echo hi > {touched}\"]")
        };
        let dir = project_x(&drill_command_rig(&command));
        let p = dir.path();
        let lock_file = p.join(".oughta/oughta.lock");
        let before = std::fs::read_to_string(&lock_file).ok();
        let (code, out) = lock(p, &[]);
        let after = std::fs::read_to_string(&lock_file).ok();
        assert_eq!(
            std::fs::read_to_string(p.join(touched))
                .ok()
                .as_deref()
                .map(str::trim),
            Some("hi"),
            "{touched}: {out}"
        );
        assert_eq!(code, 1, "{touched}: {out}");
        assert_eq!(
            out,
            "✗ not locked: the spec, the lock or a rig changed while drill cases ran (a drill probe must only look). Nothing was locked\n",
            "{touched}"
        );
        // The lock holds what it held, or what the probe wrote to it: oughta lock wrote nothing.
        if touched == ".oughta/oughta.lock" {
            assert_eq!(after.as_deref().map(str::trim), Some("hi"));
        } else {
            assert_eq!(after, before, "{touched}");
        }
    }
}
