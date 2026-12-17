#![allow(dead_code)]

use std::path::{Path, PathBuf};

use assert_cmd::Command;

/// `oughta` run in `dir`, with a clean environment for the parts that matter.
pub fn oughta(dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("oughta").unwrap();
    cmd.current_dir(dir)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1");
    cmd
}

/// A temporary directory holding a fresh project made by `oughta init`.
pub fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    dir
}

/// Writes `text` to `root/rel`, creating parent directories.
pub fn write(root: &Path, rel: &str, text: &str) -> PathBuf {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

pub fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

/// A valid rig whose probe always passes (for `when: always`).
pub const PASSING_RIG: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";

/// `oughta status --format json`, as name → entry.
pub fn status_json(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let out = oughta(dir)
        .args(["status", "--format", "json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let mut map = serde_json::Map::new();
    for e in v["oughts"].as_array().unwrap() {
        map.insert(e["name"].as_str().unwrap().to_string(), e.clone());
    }
    map.insert("<orphans>".into(), v["orphans"].clone());
    map
}

pub fn drift_of(dir: &Path, name: &str) -> String {
    status_json(dir)[name]["drift"]
        .as_str()
        .unwrap()
        .to_string()
}

/// `oughta lock ARGS`, returning (exit code, stdout).
pub fn lock(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(dir).arg("lock").args(args).output().unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap(), text)
}
