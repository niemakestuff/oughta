use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, lock, oughta, status_json, write};

#[test]
fn wip_never_read() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n  wip: true\nok:\n  intent: Ok.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/ok/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["x"]["drift"], "WIP");
    assert!(s["x"].get("needs").is_none(), "WIP oughts get no needs");
    for args in [
        &[][..],
        &["--skip-cue"][..],
        &["--skip-cue", "--drift", "MISSING,STALE,MODIFIED"][..],
    ] {
        let (code, rows) = run(p, args);
        assert_eq!(code, 0, "{args:?}");
        assert!(!rows.contains_key("x"), "{args:?}: {rows:?}");
    }
    // Naming it reports its WIP status instead of reading it.
    let (code, rows) = run(p, &["x", "--skip-cue", "--drift", "MISSING"]);
    assert_eq!(code, 1);
    assert_eq!(rows["x"]["drift"], "WIP");
    assert_eq!(rows["x"]["result"], "not_run");
    let out = oughta(p).args(["run", "--drift", "WIP"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0106"));
    oughta(p).args(["drill", "x"]).assert().code(1);
    assert_eq!(readings(p, "x"), 0, "never read");
    assert_eq!(readings(p, "ok"), 3);
}
