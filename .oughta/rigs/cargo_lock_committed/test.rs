use crate::common;
use common::{file, root};

#[test]
fn cargo_lock_is_committed() {
    assert!(root().join("Cargo.lock").is_file());
    let out = std::process::Command::new("git")
        .args(["ls-files", "--error-unmatch", "Cargo.lock"])
        .current_dir(root())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "Cargo.lock isn't tracked by git");
    let ignored = std::process::Command::new("git")
        .args(["check-ignore", "-q", "--no-index", "Cargo.lock"])
        .current_dir(root())
        .status()
        .expect("git runs");
    assert!(!ignored.success(), "Cargo.lock is git-ignored");
    let include = file("Cargo.toml")
        .lines()
        .find(|l| l.starts_with("include"))
        .unwrap_or("")
        .to_string();
    assert!(
        include.contains("\"/Cargo.lock\""),
        "the package doesn't include Cargo.lock"
    );
}
