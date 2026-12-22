use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn status_drift_details() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    assert!(status_line(p, &[], "one").ends_with("  not locked yet"));
    let dir = hourly_project();
    let p = dir.path();
    for (spec, what) in stale_specs() {
        write(p, "oughts/top.yaml", &spec);
        let line = status_line(p, &[], "one");
        assert!(line.starts_with("! STALE"), "{line}");
        assert!(
            line.ends_with(&format!("  {what} changed since lock")),
            "{line}"
        );
    }
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    assert!(status_line(p, &[], "one").ends_with("  rig changed since lock"));
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    assert!(
        status_line(p, &[], "one")
            .ends_with("  it's locked, but its rig folder .oughta/rigs/one/ is missing")
    );
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    let line = status_line(p, &[], "two");
    assert!(line.starts_with("! ORPHAN"), "{line}");
    assert!(
        line.ends_with("  not a concrete ought in the spec"),
        "{line}"
    );
}
