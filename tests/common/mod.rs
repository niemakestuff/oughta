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
