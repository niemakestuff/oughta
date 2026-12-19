use crate::common;
use crate::helpers::layout::*;
use common::{oughta, write};

#[test]
fn project_root_found_walking_up() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/t.yaml", SPEC);
    let deep = p.join("src/a/b");
    std::fs::create_dir_all(&deep).unwrap();
    let out = oughta(&deep).arg("status").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains(" x "));
    // The nearest .oughta/ wins: a nested project is its own project.
    std::fs::create_dir_all(p.join("src/inner/.oughta")).unwrap();
    std::fs::create_dir_all(p.join("src/inner/x")).unwrap();
    let out = oughta(&p.join("src/inner/x"))
        .arg("status")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing to show"));
    // No .oughta/ anywhere above: an error.
    let lone = tempfile::tempdir().unwrap();
    if lone.path().ancestors().any(|d| d.join(".oughta").is_dir()) {
        eprintln!("a .oughta/ above the temp dir leaves no place without a project; skipped");
        return;
    }
    let out = oughta(lone.path()).arg("status").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0101"));
}
