use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn unrunnable_drift_error_wording() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        for (given, shown) in [
            ("MISSING,WIP", "WIP"),
            ("MISSING,broken", "BROKEN"),
            ("MISSING,Orphan", "ORPHAN"),
            ("BROKEN", "BROKEN"),
            ("wip", "WIP"),
            ("OK", "OK"),
            ("missing,ok", "OK"),
        ] {
            let o = go(p, &[command, "--drift", given]);
            assert_eq!(o.code, 2, "{command} {given}");
            assert_eq!(o.stdout, "", "nothing runs: {command} {given}");
            let why = if shown == "OK" {
                "OK oughts are always read"
            } else {
                "there's nothing valid to run"
            };
            assert_eq!(
                o.stderr,
                format!(
                    "E0106: --drift {shown} is not allowed here: {why}. Allowed: MISSING, STALE, MODIFIED\n"
                )
            );
        }
    }
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing was read"
    );
}
