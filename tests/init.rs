mod common;

use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_creates_the_structure() {
    let dir = tempfile::tempdir().unwrap();
    // The project's own .gitignore is never touched.
    write(dir.path(), ".gitignore", "target/\n");
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    for sub in ["oughts", ".oughta/rigs", ".oughta/shared", ".oughta/audits"] {
        assert!(dir.path().join(sub).is_dir(), "{sub} missing");
    }
    let gitignore = read(dir.path(), ".oughta/.gitignore");
    assert!(gitignore.lines().any(|l| l == "rigs/*/state/"));
    assert!(gitignore.lines().any(|l| l == "run.lock"));
    assert_eq!(read(dir.path(), ".gitignore"), "target/\n");
}

#[test]
fn init_rerun_keeps_everything() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".oughta/oughta.lock", "version: 1\noughts: {}\n");
    write(p, ".oughta/rigs/a/rig.star", "x");
    write(p, ".oughta/shared/h.star", "y");
    write(p, ".oughta/rigs/a/state/last.json", "z");
    write(p, ".oughta/.gitignore", "custom\n");
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, ".oughta/rigs/a/state/last.json"), "z");
    assert_eq!(read(p, ".oughta/oughta.lock"), "version: 1\noughts: {}\n");
    assert_eq!(read(p, ".oughta/rigs/a/rig.star"), "x");
    assert_eq!(read(p, ".oughta/shared/h.star"), "y");
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\nrigs/*/state/\nrun.lock\n"
    );
}

#[test]
fn init_refuses_nested_project_without_terminal() {
    let dir = common::project();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    oughta(&sub)
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0801"));
    assert!(!sub.join(".oughta").exists());
}

#[test]
fn g10_init_refuses_inside_a_rig_of_the_same_project() {
    let dir = common::project();
    oughta(dir.path())
        .env("OUGHTA_IS_RUNNING", dir.path())
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0103"));
}

const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

const WORKFLOW: &str = ".github/workflows/oughta.yml";

#[test]
fn init_defaults_on_a_new_project_add_agents_md_and_no_ci() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md no"))
        .stdout(contains("--ci-setup github"))
        .stdout(contains("CLAUDE.md"));
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(!p.join(WORKFLOW).exists());
}

#[test]
fn init_rerun_without_flags_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p).arg("init").assert().success();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("CLAUDE.md").not());
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(!p.join(WORKFLOW).exists());

    // An earlier "no" is never overridden.
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md yes"));
    assert!(!p.join("AGENTS.md").exists());
    assert!(!p.join(WORKFLOW).exists());

    // An outdated section stays as it is without the flag.
    let outdated = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";
    write(p, "AGENTS.md", outdated);
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, "AGENTS.md"), outdated);
}

#[test]
fn init_agents_md_no_on_a_new_project_creates_no_agents_md() {
    let dir = common::project();
    assert!(!dir.path().join("AGENTS.md").exists());
}

#[test]
fn init_updates_only_the_marked_section_of_agents_md() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "AGENTS.md",
        "# Mine\n\nbefore\n<!-- oughta:start -->\nold text\n<!-- oughta:end -->\nafter\n",
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success()
        .stdout(contains("CLAUDE.md"));
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\n\nbefore\n{SECTION}\nafter\n")
    );
}

#[test]
fn init_appends_the_section_to_an_existing_agents_md() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\nkeep this");
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\nkeep this\n\n{SECTION}\n")
    );
}

#[test]
fn init_agents_md_no_keeps_an_existing_section() {
    let dir = common::project();
    let p = dir.path();
    let text = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "no"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), text);
}

#[test]
fn init_treats_a_current_section_with_crlf_line_endings_as_settled() {
    let dir = common::project();
    let p = dir.path();
    let text = format!("# Mine\r\n{}\r\n", SECTION.replace('\n', "\r\n"));
    write(p, "AGENTS.md", &text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success()
        .stdout(contains("CLAUDE.md").not());
    assert_eq!(read(p, "AGENTS.md"), text);
}

#[test]
fn init_refuses_an_unmatched_marker_in_agents_md() {
    let dir = common::project();
    let p = dir.path();
    let text = "<!-- oughta:start -->\nno end\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .code(2)
        .stderr(contains("E0802"));
    assert_eq!(read(p, "AGENTS.md"), text);
}

#[test]
fn init_ci_setup_github_writes_the_pinned_workflow() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW);
    let version = env!("CARGO_PKG_VERSION");
    assert!(workflow.contains(&format!(
        "curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.sh | sh"
    )));
    assert!(workflow.contains(&format!(
        "powershell -ExecutionPolicy Bypass -c \"irm https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.ps1 | iex\""
    )));
    for needed in [
        "push:",
        "pull_request:",
        "ubuntu-latest",
        "macos-latest",
        "windows-latest",
        "oughta drill",
    ] {
        assert!(workflow.contains(needed), "{needed} missing");
    }
    assert!(!workflow.contains("schedule"));

    // Settled: a rerun says nothing about CI and keeps the file.
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success()
        .stdout(contains("oughta.yml").not());
    assert_eq!(read(p, WORKFLOW), workflow);
}

#[test]
fn init_diffs_a_differing_workflow_and_replaces_it_only_with_the_flag() {
    let fresh = common::project();
    oughta(fresh.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let template = read(fresh.path(), WORKFLOW);

    let dir = common::project();
    let p = dir.path();
    let mine = template.replace("oughta drill", "oughta drill -v");
    write(p, WORKFLOW, &mine);
    for args in [&["init"][..], &["init", "--ci-setup", "none"][..]] {
        oughta(p)
            .args(args)
            .assert()
            .success()
            .stdout(contains("-       - run: oughta drill -v"))
            .stdout(contains("+       - run: oughta drill\n"))
            .stdout(contains("--ci-setup github"));
        assert_eq!(read(p, WORKFLOW), mine);
    }
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    assert_eq!(read(p, WORKFLOW), template);
}

#[test]
fn init_checks_the_lock_like_run() {
    for lock in [
        "<<<<<<< HEAD\nversion: 1\noughts: {}\n=======\n>>>>>>> other\n",
        "version: 1\noughts:\n  x:\n    intent_hash: nope\n",
        "version: 999\noughts: {}\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, ".oughta/oughta.lock", lock);
        let init = oughta(p).arg("init").output().unwrap();
        let run = oughta(p).arg("run").output().unwrap();
        assert_eq!(init.status.code(), Some(2), "{lock}");
        assert_eq!(run.status.code(), Some(2), "{lock}");
        assert_eq!(
            String::from_utf8_lossy(&init.stderr),
            String::from_utf8_lossy(&run.stderr),
            "the same error as run"
        );
        assert_eq!(read(p, ".oughta/oughta.lock"), lock, "nothing repaired");
    }
}

#[test]
fn init_writes_through_a_symlinked_agents_md() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, "CLAUDE.md", "# Claude\n");
    write(p, "ci.yml", "name: mine\n");
    std::fs::create_dir_all(p.join(".github/workflows")).unwrap();
    let links = [
        (p.join("CLAUDE.md"), "AGENTS.md"),
        (p.join("ci.yml"), ".github/workflows/oughta.yml"),
    ];
    for (target, link) in &links {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, p.join(link)).is_ok();
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(target, p.join(link)).is_ok();
        if !made {
            eprintln!("symlinks unavailable here; skipped");
            return;
        }
    }
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    for (_, link) in &links {
        let meta = std::fs::symlink_metadata(p.join(link)).unwrap();
        assert!(
            meta.file_type().is_symlink(),
            "{link} is no longer a symlink"
        );
    }
    let claude = read(p, "CLAUDE.md");
    assert!(
        claude.starts_with("# Claude\n\n<!-- oughta:start -->"),
        "{claude}"
    );
    assert!(read(p, "ci.yml").contains("oughta drill"));

    // A link to a file that doesn't exist yet, relative to the link's folder: the file is
    // created there.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::create_dir_all(p.join("docs")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("docs/AGENTS.md", p.join("AGENTS.md")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(r"docs\AGENTS.md", p.join("AGENTS.md")).unwrap();
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    let meta = std::fs::symlink_metadata(p.join("AGENTS.md")).unwrap();
    assert!(
        meta.file_type().is_symlink(),
        "AGENTS.md is no longer a symlink"
    );
    assert!(read(p, "docs/AGENTS.md").starts_with("<!-- oughta:start -->"));
}

#[test]
fn init_treats_a_workflow_with_a_byte_order_mark_as_current() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let text = format!("\u{feff}{}", read(p, WORKFLOW).replace('\n', "\r\n"));
    write(p, WORKFLOW, &text);
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("oughta.yml").not());
    assert_eq!(read(p, WORKFLOW), text);
}
