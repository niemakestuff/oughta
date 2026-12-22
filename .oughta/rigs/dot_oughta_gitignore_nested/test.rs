use crate::common;
use common::{oughta, read, write};

#[test]
fn dot_oughta_gitignore_nested() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, ".gitignore", "/target\n");
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    assert_eq!(
        read(p, ".gitignore"),
        "/target\n",
        "project's own file untouched"
    );
    let ignore = read(p, ".oughta/.gitignore");
    let lines: Vec<&str> = ignore.lines().collect();
    assert_eq!(lines, ["rigs/*/state/", "run.guard"], "{ignore}");
}
