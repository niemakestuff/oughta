use crate::common;
use crate::helpers::self_hosting::*;
use common::root;
use std::process::Command;

#[test]
fn agent_files_use_standard_paths_and_symlinks() {
    assert!(root().join("AGENTS.md").is_file(), "AGENTS.md missing");
    assert!(root().join(".agents").is_dir(), ".agents/ missing");
    let has_content = std::fs::read_dir(root().join(".agents"))
        .unwrap()
        .next()
        .is_some();
    assert!(has_content, ".agents/ is empty: keep a .gitkeep in it");
    assert_eq!(git_symlink("CLAUDE.md").as_deref(), Some("AGENTS.md"));
    assert_eq!(git_symlink(".claude").as_deref(), Some(".agents"));
    let tracked = Command::new("git")
        .args(["ls-files", "--", ".agents"])
        .current_dir(root())
        .output()
        .expect("git runs");
    assert!(
        !tracked.stdout.is_empty(),
        "nothing in .agents/ is committed, so .claude would dangle"
    );
}
