use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::oughta;

#[test]
fn failed_rename_exits_2_naming_the_file() {
    let dir = locked(&[("x", "always", &probe_rig("", "    return Verdict.Pass"))]);
    let p = dir.path();
    // A non-empty folder where last.json goes can't be replaced by a file, on any system.
    let target = p.join(".oughta/rigs/x/state/last.json");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("inside"), "x").unwrap();
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.starts_with("E0104: ") && err.contains("last.json: ") && !err.contains("last.json.tmp"),
        "{err}"
    );
    assert!(target.join("inside").exists(), "last.json stays as it was");
    assert!(!p.join(".oughta/rigs/x/state/last.json.tmp").exists());
}
