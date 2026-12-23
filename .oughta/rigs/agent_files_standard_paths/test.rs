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
    // No other agent's files elsewhere.
    let all = Command::new("git")
        .args(["ls-files"])
        .current_dir(root())
        .output()
        .expect("git runs");
    let all = String::from_utf8(all.stdout).unwrap();
    let stray: Vec<&str> = all.lines().filter(|path| other_agent_file(path)).collect();
    assert!(stray.is_empty(), "agent files outside .agents/: {stray:?}");
    assert!(other_agent_file(".cursor/rules/a.mdc"));
    assert!(other_agent_file(".aider.conf.yml"));
    assert!(!other_agent_file("docs/agents.md"));
}

/// Other agents' instruction files at their usual paths (CLAUDE.md and .claude are the allowed
/// symlinks).
const OTHER_AGENT_FILES: [&str; 8] = [
    "GEMINI.md",
    ".cursorrules",
    ".cursor/",
    ".windsurfrules",
    ".clinerules",
    ".github/copilot-instructions.md",
    ".github/instructions/",
    ".aider",
];

fn other_agent_file(path: &str) -> bool {
    OTHER_AGENT_FILES
        .iter()
        .any(|known| path.starts_with(known))
}
