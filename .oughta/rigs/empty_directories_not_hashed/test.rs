use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{lock, status_json};

#[test]
fn empty_directories_not_hashed() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    for rel in [".oughta/rigs/one/empty", ".oughta/shared/empty/deeper"] {
        std::fs::create_dir_all(p.join(rel)).unwrap();
        assert_eq!(status_json(p)["one"]["drift"], "OK", "{rel}");
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Nothing to lock"), "{out}");
    std::fs::remove_dir_all(p.join(".oughta/rigs/one/empty")).unwrap();
    assert_eq!(status_json(p)["one"]["drift"], "OK");
}
