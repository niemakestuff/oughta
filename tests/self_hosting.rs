//! Self-hosting: how oughta's own repository checks itself.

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

/// A native test: the cargo target it's in (`test:FILE` or `bin`) and its full name.
struct NativeTest {
    target: String,
    name: String,
}

/// Every `#[test]` in `tests/*.rs` and in the `mod tests` blocks of `src/`.
fn native_tests() -> Vec<NativeTest> {
    let mut found = Vec::new();
    let mut collect = |target: String, prefix: String, text: &str| {
        let mut pending = false;
        let mut in_tests_mod = false;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with("mod tests") {
                in_tests_mod = true;
            }
            if line.starts_with("#[test]") {
                pending = true;
                continue;
            }
            if pending && let Some(rest) = line.strip_prefix("fn ") {
                let name = rest.split(['(', '<']).next().unwrap().trim().to_string();
                let module = if in_tests_mod { "tests::" } else { "" };
                found.push(NativeTest {
                    target: target.clone(),
                    name: format!("{prefix}{module}{name}"),
                });
                pending = false;
            }
        }
    };
    for entry in std::fs::read_dir(root().join("tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            collect(format!("test:{stem}"), String::new(), &text);
        }
    }
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    for path in files {
        let rel = path.strip_prefix(root().join("src")).unwrap();
        let mut parts: Vec<String> = rel
            .with_extension("")
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        if parts.last().is_some_and(|p| p == "mod" || p == "main") {
            parts.pop();
        }
        let prefix: String = parts.iter().map(|p| format!("{p}::")).collect();
        let text = std::fs::read_to_string(&path).unwrap();
        collect("bin".to_string(), prefix, &text);
    }
    found
}

/// What one `run_tests(ctx, [...])` call in a rig selects.
struct Selection {
    /// The targets picked with `--test` or `--bin`; none means all of them.
    targets: Vec<String>,
    exact: bool,
    filters: Vec<String>,
}

impl Selection {
    fn selects(&self, test: &NativeTest) -> bool {
        if !self.targets.is_empty() && !self.targets.contains(&test.target) {
            return false;
        }
        self.filters.is_empty()
            || self.filters.iter().any(|f| {
                if self.exact {
                    test.name == *f
                } else {
                    test.name.contains(f.as_str())
                }
            })
    }
}

/// The `cargo test` arguments of every `run_tests(ctx, [...])` call in every rig.
fn rig_selections() -> Vec<Selection> {
    let mut selections = Vec::new();
    for entry in std::fs::read_dir(root().join(".oughta/rigs")).unwrap() {
        let rig = entry.unwrap().path().join("rig.star");
        let Ok(text) = std::fs::read_to_string(&rig) else {
            continue;
        };
        for call in text.split("run_tests(ctx, [").skip(1) {
            let list = call.split(']').next().unwrap();
            let args: Vec<String> = list
                .split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect();
            let mut selection = Selection {
                targets: Vec::new(),
                exact: false,
                filters: Vec::new(),
            };
            let mut after_separator = false;
            let mut i = 0;
            while i < args.len() {
                let arg = args[i].as_str();
                match (after_separator, arg) {
                    (false, "--") => after_separator = true,
                    (false, "--test") => {
                        selection.targets.push(format!("test:{}", args[i + 1]));
                        i += 1;
                    }
                    (false, "--bin") => {
                        selection.targets.push("bin".to_string());
                        i += 1;
                    }
                    (_, "--exact") => selection.exact = true,
                    (true, "--skip") => i += 1,
                    (_, flag) if flag.starts_with('-') => {}
                    (_, filter) => selection.filters.push(filter.to_string()),
                }
                i += 1;
            }
            selections.push(selection);
        }
    }
    selections
}

#[test]
#[ignore = "wip: the ought every_native_test_backs_an_ought is still being completed"]
fn every_native_test_backs_an_ought() {
    let selections = rig_selections();
    let mut unbacked: Vec<String> = native_tests()
        .into_iter()
        .filter(|test| !selections.iter().any(|s| s.selects(test)))
        .map(|test| format!("{} {}", test.target, test.name))
        .collect();
    unbacked.sort();
    assert!(
        unbacked.is_empty(),
        "{} native tests no ought's rig runs:\n{}",
        unbacked.len(),
        unbacked.join("\n")
    );
}
