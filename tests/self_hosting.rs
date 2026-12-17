//! Self-hosting (sections 11 and 12): how oughta's own repository checks itself.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn file(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The names of every `fn` in the native tests and the source.
fn test_function_names() -> Vec<String> {
    let mut files = Vec::new();
    rust_files(&root().join("tests"), &mut files);
    rust_files(&root().join("src"), &mut files);
    let mut names = Vec::new();
    for path in files {
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if let Some(rest) = line.trim_start().strip_prefix("fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                names.push(name);
            }
        }
    }
    names
}

#[test]
fn every_guarantee_has_a_test_named_after_its_id() {
    let spec = file("oughts/tool/guarantees.yaml");
    let ids: Vec<String> = spec
        .lines()
        .filter_map(|l| l.strip_suffix(':'))
        .filter(|key| {
            let b = key.as_bytes();
            b.len() > 4
                && b[0] == b'g'
                && b[1].is_ascii_digit()
                && b[2].is_ascii_digit()
                && b[3] == b'_'
        })
        .map(|key| key[..3].to_string())
        .collect();
    assert!(ids.len() >= 20, "found only {} guarantees", ids.len());
    let functions = test_function_names();
    let missing: Vec<&String> = ids
        .iter()
        .filter(|id| !functions.iter().any(|f| f.starts_with(&format!("{id}_"))))
        .collect();
    assert!(
        missing.is_empty(),
        "guarantees without a native test: {missing:?}"
    );
    for retired in ["g13", "g23"] {
        assert!(!ids.contains(&retired.to_string()), "{retired} is retired");
        assert!(
            !functions
                .iter()
                .any(|f| f.starts_with(&format!("{retired}_"))),
            "a test reuses the retired {retired}"
        );
    }
}

#[test]
fn ci_runs_every_check() {
    let ci = file(".github/workflows/ci.yml");
    for needed in [
        "push:",
        "pull_request:",
        "os: [ubuntu-latest, macos-latest, windows-latest]",
        "git config --global core.symlinks true",
        "fetch-depth: 0",
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
        "oughta drill tool",
        "oughta run tool --skip-cue",
        "run canary --format json",
        "test \"$code\" = 1",
        "grep -q '\"verdict\": \"FAIL\"' canary.json",
        "cargo-deny",
    ] {
        assert!(ci.contains(needed), "ci.yml lacks {needed}");
    }
    let order = [
        "cargo fmt --check",
        "cargo clippy",
        "cargo test",
        "drill tool",
        "run tool --skip-cue",
        "run canary",
    ];
    let mut from = 0;
    for step in order {
        let at = ci[from..]
            .find(step)
            .unwrap_or_else(|| panic!("ci.yml: {step} missing or out of order"));
        from += at + step.len();
    }
    let deny = file("deny.toml");
    for section in ["[licenses]", "[bans]", "[advisories]"] {
        assert!(deny.contains(section), "deny.toml lacks {section}");
    }
}

#[test]
fn agents_md_states_the_commit_style() {
    let agents = file("AGENTS.md");
    let start = agents
        .find("## Commits")
        .expect("AGENTS.md has a Commits section");
    let section = &agents[start..];
    for needed in [
        "Conventional Commits",
        "`type(scope): description`",
        "imperative",
        "lowercase",
        "no trailing period",
        "72 characters",
        "A body only when the title and diff can't explain the change.",
        "No attribution of any kind: no `Co-Authored-By`, session links or \"generated with\" lines.",
    ] {
        assert!(
            section.contains(needed),
            "AGENTS.md's commit style lacks {needed}"
        );
    }
}

/// The target of a symlink as git stores it, or None if `path` isn't a symlink in the index.
fn git_symlink(path: &str) -> Option<String> {
    let staged = Command::new("git")
        .args(["ls-files", "-s", "--", path])
        .current_dir(root())
        .output()
        .expect("git runs");
    let line = String::from_utf8_lossy(&staged.stdout).into_owned();
    if !line.starts_with("120000 ") {
        return None;
    }
    let blob = line.split_whitespace().nth(1)?.to_string();
    let target = Command::new("git")
        .args(["cat-file", "-p", &blob])
        .current_dir(root())
        .output()
        .expect("git runs");
    Some(
        String::from_utf8_lossy(&target.stdout)
            .trim_end_matches('/')
            .to_string(),
    )
}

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
