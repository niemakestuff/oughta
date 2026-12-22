//! Helpers of the native tests from tests/spec_behaviors.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use sha2::{Digest, Sha256};
use std::path::Path;

/// `oughta ARGS` in `p`: (exit code, stdout, stderr).
pub(crate) fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The stderr of `oughta status` on a fresh project with these files; it must exit 2.
pub(crate) fn status_error(files: &[(&str, &[u8])]) -> String {
    let dir = common::project();
    for (rel, bytes) in files {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
    let (code, out, err) = run(dir.path(), &["status"]);
    assert_eq!(code, 2, "stdout: {out}\nstderr: {err}");
    assert_eq!(err.lines().count(), 1, "one line: {err}");
    err.trim_end().to_string()
}

/// The error for a single spec file `oughts/a.yaml` holding `text`.
pub(crate) fn file_error(text: &str) -> String {
    status_error(&[("oughts/a.yaml", text.as_bytes())])
}

/// The stdout of `oughta status` on a fresh project with these files; it must exit 0.
pub(crate) fn status_ok(p: &Path) -> String {
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "stderr: {err}");
    out
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

/// A project whose spec has these concrete oughts, each with a passing rig.
pub(crate) fn project_with(names: &[&str]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: x\n");
    for name in names {
        spec.push_str(&format!(
            "{name}:\n  intent: The {name} thing.\n  checked: always\n"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    write(p, "oughts/top.yaml", &spec);
    dir
}

/// The stderr of `oughta status` with this lock text; it must exit 2.
pub(crate) fn lock_error(text: &str) -> String {
    let dir = project_with(&["one"]);
    let p = dir.path();
    write(p, ".oughta/oughta.lock", text);
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{text:?}: {err}");
    err.trim_end().to_string()
}

pub(crate) const ENTRY: &str = "  one:\n    intent_hash: \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n    checked_hash: \"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n    rig_hash: \"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc\"\n";

/// `err` is `before`, a line number, then `after`.
pub(crate) fn assert_at_a_line(err: &str, before: &str, after: &str) {
    let line = err
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
        .unwrap_or_else(|| panic!("want {before}LINE{after}: {err}"));
    assert!(
        !line.is_empty() && line.chars().all(|c| c.is_ascii_digit()),
        "{err}"
    );
}

pub(crate) const ALWAYS_HASH: &str =
    "sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd";

/// The value of `field` in the lock entry of `name`.
pub(crate) fn locked(p: &Path, name: &str, field: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    text[start + 1..]
        .lines()
        .skip(1)
        .take(3)
        .find(|l| l.trim_start().starts_with(&format!("{field}:")))
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap()
        .to_string()
}

/// The hash of the files under these `.oughta/` folders, as `rig_hash` encodes them.
pub(crate) fn encoded_hash(p: &Path, groups: &[&str]) -> String {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_string_lossy();
                out.push(rel.replace('\\', "/"));
            }
        }
    }
    let base = p.join(".oughta");
    let mut hasher = Sha256::new();
    for group in groups {
        let mut files = Vec::new();
        walk(&base.join(group), &base, &mut files);
        files.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        for rel in files {
            let raw = std::fs::read(base.join(&rel)).unwrap();
            let mut content = Vec::new();
            for (i, &b) in raw.iter().enumerate() {
                if !(b == b'\r' && raw.get(i + 1) == Some(&b'\n')) {
                    content.push(b);
                }
            }
            hasher.update(rel.as_bytes());
            hasher.update(b"\n");
            hasher.update(content.len().to_string().as_bytes());
            hasher.update(b"\n");
            hasher.update(&content);
        }
    }
    let hex: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}
