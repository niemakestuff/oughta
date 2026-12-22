//! Helpers of the native tests from tests/spec_tree.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Runs `oughta status` on a fresh project with these spec files; returns (exit code, stderr).
pub(crate) fn status_with(files: &[(&str, &str)]) -> (i32, String) {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

pub(crate) fn rejected(files: &[(&str, &str)], code: &str) -> String {
    let (exit, err) = status_with(files);
    assert_eq!(exit, 2, "{files:?}: expected {code}, got exit {exit}");
    assert!(
        err.starts_with(code),
        "{files:?}: expected {code}, got {err}"
    );
    err
}

pub(crate) fn accepted(files: &[(&str, &str)]) {
    let (exit, err) = status_with(files);
    assert_eq!(exit, 0, "{files:?}: {err}");
}

/// `oughta status --format json` entries, in output order.
pub(crate) fn entries(p: &Path, args: &[&str]) -> Vec<Value> {
    let out = oughta(p)
        .arg("status")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    v["oughts"].as_array().unwrap().clone()
}

/// A rig that returns `verdict` (a Starlark expression), with no cue.
pub(crate) fn verdict_rig(verdict: &str) -> String {
    format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return {verdict}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    )
}

pub(crate) fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/reference")
}

pub(crate) fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// name → (intent, checked, wip) for every ought in a parsed spec file, the file itself as "".
pub(crate) fn flatten(name: &str, value: &Value, out: &mut Vec<(String, String, String, String)>) {
    let text = |key: &str| {
        value[key]
            .as_str()
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };
    out.push((
        name.to_string(),
        text("intent"),
        text("checked"),
        value["wip"].to_string(),
    ));
    for (key, child) in value.as_object().unwrap() {
        if child.is_object() {
            flatten(key, child, out);
        }
    }
}

pub(crate) fn parse(text: &str) -> Vec<(String, String, String, String)> {
    let value: Value = serde_saphyr::from_str(text).unwrap();
    let mut out = Vec::new();
    flatten("", &value, &mut out);
    out
}

pub(crate) fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}
