//! Helpers of the native tests from tests/spec_lock_and_status.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, lock, oughta, read, status_json, write};
use std::path::Path;

pub(crate) const SPEC: &str = "intent: Top.\none:\n  intent: First   thing,\n    spread out.\n  checked: \"  always \"\ntwo:\n  intent: Second thing.\n  checked: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
pub(crate) fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta ARGS` in `p`, returning (exit code, stdout, stderr).
pub(crate) fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The names `status --format json` lists, in order.
pub(crate) fn names(p: &Path) -> Vec<String> {
    let (code, out, err) = run(p, &["status", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_string())
        .collect()
}

/// Links `link` to `target`, which needn't exist: a junction on Windows, a symlink elsewhere.
pub(crate) fn link_to(target: &Path, link: &Path) {
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link).is_ok();
    assert!(made, "can't make a link");
}

/// What git writes for a symbolic link with `core.symlinks` off: a plain file holding the
/// link's target, with no line break.
pub(crate) fn placeholder(p: &Path, rel: &str, target: &str) {
    std::fs::write(p.join(rel), target).unwrap();
}
