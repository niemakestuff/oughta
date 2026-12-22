//! Helpers of the native tests from tests/cli_and_workflows.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{assert_has, file, output, read, root, write};
use std::path::Path;

/// `oughta help TOPIC`'s output.
pub(crate) fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help", topic]);
    assert_eq!(code, 0, "{err}");
    out
}

pub(crate) const COMMANDS: [&str; 7] =
    ["init", "run", "drill", "status", "lock", "history", "help"];

pub(crate) fn help_index() -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, _) = output(dir.path(), &["help"]);
    assert_eq!(code, 0);
    out
}

/// The line of `oughta COMMAND --help` describing `flag`.
pub(crate) fn flag_line(command: &str, flag: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, _) = output(dir.path(), &[command, "--help"]);
    assert_eq!(code, 0);
    out.lines()
        .find(|l| l.split_whitespace().any(|w| w == flag))
        .unwrap_or_else(|| panic!("oughta {command} --help has no {flag}:\n{out}"))
        .to_string()
}

pub(crate) const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

pub(crate) const HINT: &str = "Agents that read a different file won't see it: point that file at AGENTS.md (CLAUDE.md can import it with the line @AGENTS.md).";

pub(crate) const NAME: &str = "20261217T084700Z-k3f9.yaml";

/// A valid log with one new finding (id 1) and no optional fields.
pub(crate) const LOG: &str = "format_version: 1
kind: formal
scope: [billing]
initiated_by: ci
agent:
  model: claude-opus-5-5
  harness: Claude Code
started_at: 2026-12-17T08:47:00Z
ended_at: 2026-12-17T09:12:41Z
finished: true
commit: 4f2a9c1e
environment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }
oughts:
  login_rate_limited: { intent_hash: a, checked_hash: b, rig_hash: c }
summary: Nothing to fix.
findings:
  - id: 1
    ought: login_rate_limited
    kind: OK
    status: new
    evidence: Checks every part of the intent.
    suggested_fix: \"\"
";

/// `oughta status` on a project holding the log `text`: (exit code, stderr).
pub(crate) fn check_log(text: &str) -> (i32, String) {
    let dir = common::project();
    write(dir.path(), &format!(".oughta/audits/{NAME}"), text);
    let (code, _, err) = output(dir.path(), &["status"]);
    (code, err.trim_end().to_string())
}

pub(crate) fn assert_e0601(text: &str, field: &str) {
    let (code, err) = check_log(text);
    assert_eq!(code, 2, "{err}");
    assert!(err.starts_with("E0601: "), "{err}");
    assert!(err.contains(&format!("`{field}`")), "want {field}: {err}");
}

/// The text of `.github/workflows/ci.yml`'s job `name`, up to the next job.
pub(crate) fn ci_job(name: &str) -> String {
    let ci = file(".github/workflows/ci.yml");
    let start = ci
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("ci.yml has no job {name}"));
    let mut lines = ci[start + 1..].lines();
    let mut job = format!("{}\n", lines.next().unwrap());
    for line in lines.take_while(|l| !(l.starts_with("  ") && !l.starts_with("   "))) {
        job.push_str(line);
        job.push('\n');
    }
    job
}

/// Where `job`'s first cargo step starts.
pub(crate) fn first_cargo_step(job: &str) -> usize {
    job.find("run: cargo ").expect("a cargo step")
}

/// The jobs of a workflow: each job's name and its lines.
pub(crate) fn workflow_jobs(workflow: &str) -> Vec<(String, String)> {
    let start = workflow.find("\njobs:\n").expect("a jobs section") + "\njobs:\n".len();
    let mut jobs: Vec<(String, String)> = Vec::new();
    for line in workflow[start..].lines() {
        let header = line
            .strip_prefix("  ")
            .and_then(|l| l.strip_suffix(':'))
            .filter(|l| {
                !l.is_empty()
                    && l.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
            });
        if let Some(name) = header {
            jobs.push((name.to_string(), String::new()));
        } else if let Some((_, body)) = jobs.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    jobs
}

/// Whether `label` names a hosted runner image GitHub has retired: macOS 13 and older, Ubuntu
/// 20.04 and older, Windows Server 2019 and older, with any suffix (macos-13-xlarge).
pub(crate) fn retired_runner(label: &str) -> bool {
    let number = |rest: &str| -> Option<f64> {
        let digits: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let after = &rest[digits.len()..];
        let ends = after.is_empty() || after.starts_with('-');
        if ends { digits.parse().ok() } else { None }
    };
    if let Some(rest) = label.strip_prefix("macos-") {
        number(rest).is_some_and(|n| n < 14.0)
    } else if let Some(rest) = label.strip_prefix("ubuntu-") {
        number(rest).is_some_and(|n| n < 22.0)
    } else if let Some(rest) = label.strip_prefix("windows-") {
        number(rest).is_some_and(|n| (2000.0..=2019.0).contains(&n))
    } else {
        false
    }
}
