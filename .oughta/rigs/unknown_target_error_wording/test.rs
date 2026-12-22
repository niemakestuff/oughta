use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn unknown_target_error_wording() {
    // A locked, passing ought next to the typo, and a WIP one: every command that takes targets
    // refuses the whole command, so nothing runs and nothing is written.
    let dir = project(
        &spec(
            &[("x", "always")],
            "w:\n  intent: w.\n  checked: always\n  wip: true\n",
        ),
        &[("x", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    let lock_before = common::read(p, ".oughta/oughta.lock");
    for command in ["run", "drill", "status", "lock", "history"] {
        for targets in [&["nope"][..], &["x", "nope"]] {
            let o = go(p, &[&[command][..], targets].concat());
            assert_eq!(o.code, 2, "{command} {targets:?}");
            assert_eq!(
                o.stderr,
                "E0102: `nope` is not an ought in the spec. Run `oughta status` to list the oughts\n",
                "{command} {targets:?}"
            );
            assert_eq!(o.stdout, "", "{command} {targets:?}");
        }
        let o = go(p, &[command, "w"]);
        assert_ne!(
            o.code, 2,
            "{command}: a WIP ought is a valid target: {}",
            o.stderr
        );
    }
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_before);
    let state = p.join(".oughta/rigs/x/state");
    let written = std::fs::read_dir(&state).map(|d| d.count()).unwrap_or(0);
    assert_eq!(written, 0, "a reading was written to {}", state.display());
}
