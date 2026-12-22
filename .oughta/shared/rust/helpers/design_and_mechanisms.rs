//! Helpers of the native tests from tests/design_and_mechanisms.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{lock, oughta, read, root, rust_files, write};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// A fresh project with the oughts `(name, checked)` under the abstract `t`, each with its rig.
pub(crate) fn project(oughts: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for (name, checked, rig) in oughts {
        spec.push_str(&format!(
            "{name}:\n  intent: {name}.\n  checked: {checked}\n"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), rig);
    }
    write(p, "oughts/t.yaml", &spec);
    dir
}

/// The same, locked.
pub(crate) fn locked(oughts: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let dir = project(oughts);
    let (code, out) = lock(dir.path(), &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// `oughta ARGS --format json` with `env`: the exit code and the rows by name.
pub(crate) fn rows(
    p: &Path,
    args: &[&str],
    env: &[(&str, &str)],
) -> (i32, serde_json::Map<String, Value>) {
    let mut cmd = oughta(p);
    cmd.args(args).args(["--format", "json"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut map = serde_json::Map::new();
    for row in v["oughts"].as_array().unwrap() {
        map.insert(row["name"].as_str().unwrap().to_string(), row.clone());
    }
    (out.status.code().unwrap(), map)
}

/// The verdict and reason of `name` in one `oughta ARGS --format json`.
pub(crate) fn verdict(
    p: &Path,
    name: &str,
    args: &[&str],
    env: &[(&str, &str)],
) -> (String, String) {
    let (_, rows) = rows(p, args, env);
    let row = &rows[name];
    (
        row["verdict"].as_str().unwrap_or("").to_string(),
        row["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// A rig for `checked: always` whose probe is `body` under `def probe(ctx: ProbeContext{store})`.
pub(crate) fn probe_rig(store: &str, body: &str) -> String {
    format!(
        "def probe(ctx: ProbeContext{store}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A command that sleeps for 30 seconds, as a Starlark list.
pub(crate) fn sleep_30() -> &'static str {
    if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    }
}

/// Copies `from` into `to`, leaving out build output (`target/`).
pub(crate) fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "target" {
                copy_dir(&entry.path(), &dest);
            }
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

/// A fresh copy of the cookbook recipe `name`.
pub(crate) fn recipe(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join(name);
    copy_dir(&root().join("examples/cookbook").join(name), &to);
    (dir, to)
}

pub(crate) fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Makes `dir` a git repository with everything in it committed.
pub(crate) fn commit_all(dir: &Path) {
    git(dir, &["init", "-q"]);
    git(dir, &["config", "core.autocrlf", "false"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "recipe"]);
}

/// `oughta run ARGS` in a recipe: (exit code, stdout).
pub(crate) fn run_recipe(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(dir).arg("run").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

/// `(file, line)` of every line in src/ containing one of `needles`, file relative to src/.
pub(crate) fn src_lines(needles: &[&str]) -> Vec<(String, String)> {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut found = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        for line in std::fs::read_to_string(&f).unwrap().lines() {
            if needles.iter().any(|n| line.contains(n)) {
                found.push((rel.clone(), line.trim().to_string()));
            }
        }
    }
    found
}

pub(crate) fn release_tags() -> Vec<String> {
    let out = Command::new("git")
        .args(["tag", "--list", "v*"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}
