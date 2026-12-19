#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/init.rs"]
mod helpers;

use helpers::*;

use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_asks_only_when_stdin_and_stdout_are_terminals() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    // Inside another project, init asks on a terminal ("create a separate project here? [y/N]")
    // and refuses with E0801 otherwise. With only one of the two streams a terminal, it must
    // not ask: asking would wait for an answer on the terminal, or take the empty answer from
    // the pipe and create nothing.
    let dir = common::project();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    for stdin_is_terminal in [true, false] {
        let (terminal_in, terminal_out, _keep) = terminal();
        let mut command = std::process::Command::new(common::bin());
        command
            .arg("init")
            .current_dir(&sub)
            .env_remove("OUGHTA_IS_RUNNING")
            .stderr(Stdio::piped());
        if stdin_is_terminal {
            command.stdin(terminal_in).stdout(Stdio::piped());
        } else {
            command.stdin(Stdio::piped()).stdout(terminal_out);
        }
        let mut child = command.spawn().unwrap();
        drop(child.stdin.take());
        let Some(status) = child
            .wait_timeout(std::time::Duration::from_secs(20))
            .unwrap()
        else {
            let _ = child.kill();
            let _ = child.wait();
            panic!("stdin is a terminal: {stdin_is_terminal}; init waited for an answer");
        };
        let mut err = String::new();
        std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut err).unwrap();
        assert_eq!(
            status.code(),
            Some(2),
            "stdin is a terminal: {stdin_is_terminal}; {err}"
        );
        assert!(err.contains("E0801"), "{err}");
        assert!(!sub.join(".oughta").exists());
    }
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
        .stdout(contains("AGENTS.md").not());
    assert_eq!(read(p, "AGENTS.md"), text);
}

#[test]
fn init_markers_only_on_their_own_lines() {
    let prose =
        "# Mine\n\nSections sit between `<!-- oughta:start -->` and `<!-- oughta:end -->`.\n";
    // No section yet: the prose is kept and the section appended.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", prose);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), format!("{prose}\n{SECTION}\n"));
    // A re-run finds the section current.
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not());
    // An old section, its markers indented: updated, the prose kept.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "AGENTS.md",
        &format!("{prose}\n  <!-- oughta:start -->\nold\n<!-- oughta:end -->  \nafter\n"),
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("{prose}\n  {SECTION}  \nafter\n")
    );
    // Only mentioned, the end marker isn't an unmatched one.
    let dir = common::project();
    let p = dir.path();
    let text = "Ends at `<!-- oughta:end -->`.\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), format!("{text}\n{SECTION}\n"));
}

#[test]
fn init_unreadable_agents_md_refused_only_when_writing() {
    // UTF-16, as Windows PowerShell 5.1 writes with `>`.
    let utf16: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain("# Mine\r\n".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("AGENTS.md"), &utf16).unwrap();
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "github"])
        .assert()
        .success();
    assert!(p.join(".github/workflows/oughta.yml").is_file());
    oughta(p).arg("init").assert().success().stdout(contains(
        "AGENTS.md: no oughta section; left as it is (`oughta init --agents-md yes` writes it).",
    ));
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .code(2)
        .stderr(predicate::str::starts_with("E0104: "));
    assert_eq!(std::fs::read(p.join("AGENTS.md")).unwrap(), utf16);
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
    // Triggered only on push and pull request.
    assert!(
        workflow.contains("\non:\n  push:\n  pull_request:\n\njobs:\n"),
        "{workflow}"
    );
    for needed in [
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
        .stdout(contains("oughta.yml").not())
        .stdout(contains("CI").not())
        .stdout(contains("workflow").not());
    assert_eq!(read(p, WORKFLOW), workflow);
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
