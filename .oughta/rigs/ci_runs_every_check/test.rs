use crate::common;
use common::file;

#[test]
fn ci_runs_every_check() {
    // A step's name says nothing about what it runs: only the rest counts.
    let ci: String = file(".github/workflows/ci.yml")
        .lines()
        .filter(|l| !l.trim_start().starts_with("- name:"))
        .map(|l| format!("{l}\n"))
        .collect();
    for needed in [
        "push:
    branches: [main]",
        "pull_request:",
        "group: ci-${{ github.ref }}",
        "cancel-in-progress: true",
        "os: [ubuntu-latest, macos-latest, windows-latest]",
        "git config --global core.symlinks true",
        "fetch-depth: 0",
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo clippy --all-targets --target x86_64-apple-darwin -- -D warnings",
        "cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings",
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
    // Lint runs once, on Linux, for every target: only the test job needs each system.
    let lint = &ci[ci.find("  lint:").unwrap()..ci.find("  test:").unwrap()];
    assert!(lint.contains("runs-on: ubuntu-latest"), "{lint}");
    assert!(!lint.contains("matrix"), "{lint}");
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
