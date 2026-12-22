use crate::common;
use common::{PASSING_RIG, drift_of, lock, oughta, read, write};

#[test]
fn nothing_outside_oughta_hashed() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, "src/a.rs", "fn a() {}\n");
    assert_eq!(lock(p, &[]).0, 0);
    let before = read(p, ".oughta/oughta.lock");
    // The subject, its native tests, its pins and other oughts aren't in x's rig_hash.
    write(p, "src/a.rs", "fn a() { changed() }\n");
    write(p, "tests/native.rs", "#[test]\nfn t() {}\n");
    write(p, "Cargo.lock", "# pinned\n");
    write(p, "oughts/other.yaml", "intent: Other.\nchecked: always\n");
    assert_eq!(drift_of(p, "x"), "OK");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    oughta(p).args(["run", "x"]).assert().success();
}
