//! Helpers of the native tests from tests/spec.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{oughta, write};
use predicates::str::contains;

/// Runs `oughta status` on a project whose spec has these files; returns stderr.
pub(crate) fn status_error(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(2),
        "stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stderr).unwrap()
}

pub(crate) fn status_ok(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
