use crate::helpers::cookbook::*;
use std::path::Path;

#[test]
fn meta_ought_recipe_works_in_a_subfolder() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let project = repo.join("apps/meta_ought");
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cookbook/meta_ought"),
        &project,
    );
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "recipe"]);
    // A temporary directory of its own, so no other reading shares its copy's path.
    let tmp = dir.path().join("tmp");
    std::fs::create_dir(&tmp).unwrap();
    let tmp = tmp.to_str().unwrap();
    let (code, rows) = read_rows(
        &project,
        &["--skip-cue"],
        &[("TMPDIR", tmp), ("TEMP", tmp)],
        &[],
    );
    assert_eq!(code, 0, "{rows:?}");
    assert_eq!(rows["debug_check_can_fail"].0, "PASS", "{rows:?}");
    // The working tree is never touched, and the copy is gone.
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&status.stdout), "");
    let worktrees = std::process::Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(&repo)
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&worktrees.stdout).into_owned();
    assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
}
