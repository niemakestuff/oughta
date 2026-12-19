use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::oughta;

#[test]
fn is_running_missing_path() {
    let dir = locked_project();
    let p = dir.path();
    let gone = p.join("no_such_dir");
    for args in [&["lock"][..], &["run", "one"], &["drill", "one"]] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", &gone)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
