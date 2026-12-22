use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{oughta, read, write};

#[test]
fn spec_lock_e0504_older() {
    let message = "E0504: .oughta/oughta.lock has format version 1, from an older oughta, and this oughta reads only format version 2. Run `oughta lock` to lock every ought anew (`oughta help upgrade`)";
    // Whatever fields it has: an older lock isn't read past its version.
    for text in [
        "version: 1\noughts: {}\n".to_string(),
        "version: 1\noughts:\n  one:\n    when_hash: x\n".to_string(),
        "version: 1\nan_old_field: [1, 2]\n".to_string(),
    ] {
        assert_eq!(lock_error(&text), message, "{text:?}");
    }
    let dir = project_with(&["one"]);
    let p = dir.path();
    write(
        p,
        ".oughta/oughta.lock",
        "version: 1\noughts:\n  one:\n    when_hash: x\n",
    );
    oughta(p).arg("init").assert().success();
    let out = oughta(p).arg("lock").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert_eq!(
        stdout.lines().next(),
        Some(
            "! the lock had format version 1, from an older oughta: its entries were ignored, and every ought is locked anew"
        ),
        "{stdout}"
    );
    assert!(stdout.contains("✓ locked: one"), "{stdout}");
    assert!(read(p, ".oughta/oughta.lock").starts_with("format_version: 2\noughts:\n  one:\n"));
}
