use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{lock, oughta, read, root, write};

#[test]
fn audit_logs_and_state_not_in_rig_hash() {
    let dir = locked(&[(
        "x",
        "always",
        &probe_rig("[int]", "    ctx.write_store(1)\n    return Verdict.Pass"),
    )]);
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    // Readings write state/, and audit logs come and go.
    oughta(p).arg("run").assert().success();
    for name in ["20261102T031500Z-m81q.yaml", "20261217T084700Z-k3f9.yaml"] {
        std::fs::copy(
            root()
                .join(".oughta/shared/rust/fixtures/audits")
                .join(name),
            p.join(".oughta/audits").join(name),
        )
        .unwrap();
    }
    write(p, ".oughta/rigs/x/state/notes.txt", "scratch\n");
    assert_eq!(common::drift_of(p, "x"), "OK");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Nothing to lock"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    // Deleting them changes nothing either.
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    std::fs::remove_file(p.join(".oughta/audits/20261217T084700Z-k3f9.yaml")).unwrap();
    assert_eq!(common::drift_of(p, "x"), "OK");
    oughta(p).arg("run").assert().success();
}
