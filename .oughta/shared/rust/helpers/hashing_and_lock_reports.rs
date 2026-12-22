//! Helpers of the native tests from tests/hashing_and_lock_reports.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, lock, oughta, read, status_json, write};
use std::path::Path;

/// `oughta ARGS` in `p`, returning (exit code, stdout, stderr).
pub(crate) fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The error `oughta status` exits 2 with, for a spec of `files`.
pub(crate) fn spec_error(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    let p = dir.path();
    for (rel, text) in files {
        write(p, rel, text);
    }
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{out}");
    err.trim_end().to_string()
}

/// A project whose oughts are `(name, intent)` keys of `oughts/top.yaml`, in that order, each
/// with a passing rig, locked.
pub(crate) fn locked(oughts: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write_top(p, oughts);
    for (name, _) in oughts {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

pub(crate) fn write_top(p: &Path, oughts: &[(&str, &str)]) {
    let mut text = String::from("intent: Top.\n");
    for (name, intent) in oughts {
        text.push_str(&format!("{name}:\n  intent: {intent}\n  checked: always\n"));
    }
    write(p, "oughts/top.yaml", &text);
}

/// Links `link` to the directory `target`: a junction on Windows, a symlink elsewhere.
/// Returns false where the system won't make one.
pub(crate) fn link_dir(target: &Path, link: &Path) -> bool {
    #[cfg(windows)]
    {
        // cmd reads a `/` in a path as a switch.
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .is_ok_and(|o| o.status.success())
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

/// Removes a link made by `link_dir`, not what it points to: a junction is a directory to
/// Windows, a symlink a file to Unix.
pub(crate) fn unlink_dir(link: &Path) {
    if cfg!(windows) {
        std::fs::remove_dir(link).unwrap();
    } else {
        std::fs::remove_file(link).unwrap();
    }
}

pub(crate) fn status_line(p: &Path, name: &str) -> String {
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{err}");
    out.lines()
        .find(|l| l.split_whitespace().nth(2) == Some(name))
        .unwrap_or_else(|| panic!("{out}"))
        .to_string()
}
