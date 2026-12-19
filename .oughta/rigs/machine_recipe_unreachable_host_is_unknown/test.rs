use crate::helpers::cookbook::*;

#[test]
fn machine_recipe_unreachable_host_is_unknown() {
    let (_d, r) = fresh("machine");
    let (code, rows) = read_rows(
        &r,
        &["--skip-cue"],
        &[("WEB_HOST", "nobody@oughta-test.invalid")],
        &[],
    );
    assert_eq!(code, 1);
    for name in ["backups_fresh", "disk_has_room"] {
        let (v, reason) = &rows[name];
        assert_eq!(v, "UNKNOWN", "{name}: {reason}");
    }
    let (_, rows) = read_rows(&r, &["--skip-cue"], &[], &["WEB_HOST"]);
    for name in ["backups_fresh", "disk_has_room"] {
        let (v, reason) = &rows[name];
        assert_eq!(v, "ERROR", "{name}: {reason}");
        assert!(reason.contains("WEB_HOST"), "{name}: {reason}");
    }
}
