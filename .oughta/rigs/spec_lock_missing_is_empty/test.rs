use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{drift_of, write};

#[test]
fn spec_lock_missing_is_empty() {
    let dir = project_with(&["one"]);
    let p = dir.path();
    assert!(!p.join(".oughta/oughta.lock").exists());
    // None means no lock file at all.
    for text in [
        None,
        Some("format_version: 2\n"),
        Some("format_version: 2\noughts:\n"),
        Some("format_version: 2\noughts: {}\n"),
    ] {
        match text {
            Some(text) => {
                write(p, ".oughta/oughta.lock", text);
            }
            None => {
                let _ = std::fs::remove_file(p.join(".oughta/oughta.lock"));
            }
        }
        assert_eq!(drift_of(p, "one"), "MISSING", "{text:?}");
        // No command fails on it; lock comes last, as it writes the lock.
        for args in [
            &["status"][..],
            &["run"],
            &["drill"],
            &["history"],
            &["lock"],
        ] {
            let (code, out, err) = run(p, args);
            assert_ne!(code, 2, "{text:?} {args:?}: {out}{err}");
        }
    }
}
