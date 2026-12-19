//! Self-hosting: how oughta's own repository checks itself.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/self_hosting.rs"]
mod helpers;

use helpers::*;

use common::{file, root};

use std::process::Command;

#[test]
fn every_guarantee_has_a_test_named_after_its_id() {
    let spec = file("oughts/tool/project/guarantees.yaml");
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
    // Only #[test] functions count, not helpers named like one.
    let tests: Vec<String> = native_tests()
        .into_iter()
        .map(|t| t.name.rsplit("::").next().unwrap().to_string())
        .collect();
    let missing: Vec<&String> = ids
        .iter()
        .filter(|id| !tests.iter().any(|f| f.starts_with(&format!("{id}_"))))
        .collect();
    assert!(
        missing.is_empty(),
        "guarantees without a native test: {missing:?}"
    );
    // Retired IDs: no ought anywhere in the spec, and no function, uses them.
    let functions = test_function_names();
    let mut specs = Vec::new();
    yaml_files(&root().join("oughts"), &mut specs);
    for retired in ["g13", "g23"] {
        for path in &specs {
            let text = std::fs::read_to_string(path).unwrap();
            assert!(
                !text
                    .lines()
                    .any(|l| l.trim_start().starts_with(&format!("{retired}_"))),
                "{} uses the retired {retired}",
                path.display()
            );
        }
        assert!(
            !functions
                .iter()
                .any(|f| f.starts_with(&format!("{retired}_"))),
            "a function reuses the retired {retired}"
        );
    }
}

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

#[test]
fn every_native_test_backs_an_ought() {
    // A test is run by a rig, or named after an ought whose rig checks the same behavior inside
    // the boundary.
    let oughts = counting_oughts();
    let selections = rig_selections(&oughts);
    let named_after_an_ought = |test: &NativeTest| {
        oughts
            .iter()
            .any(|o| test.name.rsplit("::").next() == Some(o))
    };
    let mut unbacked: Vec<String> = native_tests()
        .into_iter()
        .filter(|test| !selections.iter().any(|s| s.selects(test)) && !named_after_an_ought(test))
        .map(|test| format!("{} {}", test.target, test.name))
        .collect();
    unbacked.sort();
    assert!(
        unbacked.is_empty(),
        "{} native tests no ought's rig runs, and named after no ought:\n{}",
        unbacked.len(),
        unbacked.join("\n")
    );
}

// ---------------------------------------------------------------------------------------------
// The shared helpers of oughta's own rigs (.oughta/shared/), run in a fresh project.

#[test]
fn shared_run_tests_needs_a_matching_test() {
    let dir = shared_project(
        "load(\"shared:cargo_test.star\", \"run_tests\")\n\n\
         def probe(ctx: Context, FILTER: str, ONLY_ON: str = \"\") -> Verdict:\n    \
         return run_tests(ctx, [\"--manifest-path\", \"sample/Cargo.toml\", \"--\", \"--exact\", FILTER], only_on = ONLY_ON)\n\n\
         def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n",
    );
    let p = dir.path();
    common::write(
        p,
        "sample/Cargo.toml",
        "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    common::write(
        p,
        "sample/src/lib.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn passes() {}\n\n    #[test]\n    fn fails() {\n        panic!(\"no\");\n    }\n\n    #[test]\n    fn skips() {\n        eprintln!(\"nothing to check here; skipped\");\n    }\n}\n",
    );
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::passes")]);
    assert_eq!(verdict, "PASS", "{reason}");
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::fails")]);
    assert_eq!(verdict, "FAIL", "{reason}");
    assert!(
        reason.starts_with("cargo test exited 101 with 1 failed:\n"),
        "{reason}"
    );
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::no_such_test")]);
    assert_eq!(
        (verdict.as_str(), reason.as_str()),
        (
            "FAIL",
            "no native test matched (none exists, or all are disabled on this platform), so nothing shows this ought"
        )
    );
    // A test that returned early, saying it skipped, checked nothing.
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::skips")]);
    assert_eq!(
        (verdict.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "a native test checked nothing on this machine:\ntests::skips: nothing to check here; skipped"
        )
    );
    // An ought about other systems only holds here with nothing to run; one about this system
    // runs its tests.
    let (here, elsewhere) = if cfg!(windows) {
        ("windows", "unix")
    } else {
        ("unix", "windows")
    };
    for (only_on, expected) in [(elsewhere, "PASS"), (here, "FAIL")] {
        let (verdict, reason, _) = read_x(
            p,
            &[("FILTER", "tests::no_such_test"), ("ONLY_ON", only_on)],
        );
        assert_eq!(verdict, expected, "only_on {only_on}: {reason}");
    }
}

#[test]
fn shared_changed_fires_on_any_change() {
    // The probe calls the cue helper, so its 1-second limit can't make the test flaky.
    let dir = shared_project(
        "load(\"shared:changed.star\", \"changed\")\n\n\
         def probe(ctx: Context[str]) -> Verdict:\n    \
         print(\"fired\" if changed(ctx, [\"src\"]) else \"quiet\")\n    \
         text = ctx.read_file(\"src/a.txt\")\n    \
         if text.is_ok and \"fail\" in text.value:\n        return Verdict.Fail(\"asked to\")\n    \
         return Verdict.Pass\n\n\
         def main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(p)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    common::write(p, "src/a.txt", "one\n");
    common::write(p, "README.md", "readme\n");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "start"]);
    let fired = |expected: &str, verdict: &str, step: &str| {
        let (v, reason, output) = read_x(p, &[]);
        assert_eq!(
            (v.as_str(), output.as_str()),
            (verdict, expected),
            "{step}: {reason}"
        );
    };
    fired("fired", "PASS", "never read");
    fired("quiet", "PASS", "nothing changed");
    common::write(p, "src/a.txt", "two\n");
    fired("fired", "PASS", "an edit");
    fired("quiet", "PASS", "nothing changed since");
    common::write(p, "src/a.txt", "three\n");
    fired("fired", "PASS", "another edit to a modified file");
    common::write(p, "src/new.txt", "new\n");
    fired("fired", "PASS", "an untracked file");
    common::write(p, "README.md", "changed\n");
    fired("quiet", "PASS", "a change outside the paths");
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "next"]);
    fired("fired", "PASS", "a commit");
    common::write(p, "src/a.txt", "fail\n");
    fired("fired", "FAIL", "a failing edit");
    fired("fired", "FAIL", "not passing, unchanged");
    common::write(p, "src/a.txt", "fixed\n");
    fired("fired", "PASS", "a fix");
    fired("quiet", "PASS", "passing, unchanged");
    std::fs::remove_dir_all(p.join(".git")).unwrap();
    fired("fired", "PASS", "no git");
    fired("fired", "PASS", "still no git");
}

#[test]
fn guarantee_ids_never_reused() {
    let spec = file("oughts/tool/project/guarantees.yaml");
    let page = file("docs/reference/guarantees.md");
    let names: Vec<&str> = spec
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
        .collect();
    let mut ids: Vec<&str> = names.iter().map(|n| &n[..3]).collect();
    ids.sort();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count, "a guarantee ID is used twice: {names:?}");
    // One row per guarantee, under its own ID, and no other row.
    let rows: Vec<(String, String)> = page
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            let id = cells.get(1)?;
            let ought = cells.get(2)?;
            (id.starts_with('G') && id[1..].chars().all(|c| c.is_ascii_digit()))
                .then(|| (id.to_string(), ought.trim_matches('`').to_string()))
        })
        .collect();
    assert_eq!(rows.len(), names.len(), "{rows:?}");
    for name in &names {
        let id = format!("G{}", name[1..3].parse::<u32>().unwrap());
        assert!(
            rows.iter().any(|(i, o)| *i == id && o == name),
            "docs/reference/guarantees.md has no row {id} for {name}"
        );
    }
    for retired in ["G13", "G23"] {
        assert!(
            !rows.iter().any(|(i, _)| i == retired),
            "{retired} is retired"
        );
    }
}
