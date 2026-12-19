//! What `oughta help`, `oughta init` and audit-log validation do, what the docs teach, and
//! how oughta is packaged.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/docs_behaviors.rs"]
mod helpers;

use helpers::*;

use common::{oughta, output, read, write};

// ---------------------------------------------------------------------------------------------
// oughta help

// ---------------------------------------------------------------------------------------------
// Audit logs

#[test]
fn audit_e0602_file_name_is_the_id() {
    assert_valid(&[("20261217T084700Z-0a9z.yaml", LOG)]);
    for name in [
        "audit.yaml",
        "20261217T084700Z-K3F9.yaml",
        "20261217T084700Z-k3f.yaml",
        "20261217T084700Z-k3f9x.yaml",
        "20261217T084700-k3f9.yaml",
        "20261217T084700Z_k3f9.yaml",
        "2026-12-17T084700Z-k3f9.yaml",
    ] {
        assert_error(
            &[(name, LOG)],
            &format!(
                "E0602: .oughta/audits/{name}: an audit log's file name is its ID: its start time in UTC, `-` and four lowercase letters or digits, like `20261217T084700Z-k3f9.yaml`. Rename the file to match its `started_at`"
            ),
        );
    }
}

#[test]
fn audit_e0609_ended_at_not_before_started_at() {
    // An hour before it started, and 08:00Z written with an offset.
    for ended_at in ["2026-12-17T07:47:00Z", "2026-12-17T09:00:00+01:00"] {
        assert_error(
            &[(NAME, &LOG.replace("2026-12-17T09:12:41Z", ended_at))],
            &format!(
                "E0609: .oughta/audits/{NAME}: `ended_at` is {ended_at}, before `started_at` 2026-12-17T08:47:00Z. Fix the times: an audit ends after it starts"
            ),
        );
    }
    // Ending when it started, or at a later time written with an offset, is valid.
    for ended_at in ["2026-12-17T08:47:00Z", "2026-12-17T09:50:00+01:00"] {
        assert_valid(&[(NAME, &LOG.replace("2026-12-17T09:12:41Z", ended_at))]);
    }
}

#[test]
fn audit_e0606_earlier_matches_status() {
    let file = format!(".oughta/audits/{NAME}");
    let earlier = earlier_log();
    let with = |status: &str, reference: Option<&str>| {
        let mut replacement = format!("status: {status}");
        if let Some(r) = reference {
            replacement.push_str(&format!("\n    earlier: {r}"));
        }
        LOG.replace("status: new", &replacement)
    };
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &with("new", Some("20261102T031500Z-m81q#1"))),
        ],
        &format!(
            "E0606: {file}: finding 1: `status` is new, so remove `earlier`: a new finding has no earlier one"
        ),
    );
    for status in ["still_open", "resolved"] {
        assert_error(
            &[(NAME, &with(status, None))],
            &format!(
                "E0606: {file}: finding 1: `status` is still_open or resolved, so `earlier` is required: the earlier finding, as `<audit id>#<finding id>`"
            ),
        );
    }
    for bad in [
        "20261102T031500Z-m81q",
        "20261102T031500Z-m81q#",
        "m81q#1",
        "20261102T031500Z-m81q#one",
        "20261102T031500Z-m81q.yaml#1",
    ] {
        assert_error(
            &[(EARLIER, &earlier), (NAME, &with("resolved", Some(bad)))],
            &format!(
                "E0606: {file}: finding 1: `earlier` must be `<audit id>#<finding id>`, like `20261102T031500Z-m81q#2`"
            ),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// oughta init

#[test]
fn init_keeps_line_endings() {
    let crlf = |s: &str| s.replace('\n', "\r\n");
    // Appended to a CRLF file.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\r\nkeep\r\n");
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\r\nkeep\r\n\r\n{}\r\n", crlf(SECTION))
    );
    // Updated in a CRLF file.
    write(
        p,
        "AGENTS.md",
        "# Mine\r\n<!-- oughta:start -->\r\nold\r\n<!-- oughta:end -->\r\nafter\r\n",
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\r\n{}\r\nafter\r\n", crlf(SECTION))
    );
    // A CRLF copy of the current workflow is current: left alone, and nothing said.
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = crlf(&read(p, WORKFLOW));
    write(p, WORKFLOW, &workflow);
    let (code, out, _) = output(p, &["init", "--ci-setup", "github"]);
    assert_eq!(code, 0);
    assert!(!out.contains("oughta.yml"), "{out}");
    assert_eq!(read(p, WORKFLOW), workflow);
}

#[test]
fn init_diff_marks_lines() {
    let dir = common::project();
    let p = dir.path();
    write(p, WORKFLOW, "name: mine\non:\n  push:\n");
    let (_, out, _) = output(p, &["init"]);
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| {
            *l == ".github/workflows/oughta.yml differs from the one this oughta writes (- yours, + this version's):"
        })
        .unwrap_or_else(|| panic!("no diff header:\n{out}"));
    assert_eq!(lines[at + 1], "- name: mine");
    assert_eq!(lines[at + 2], "+ name: oughta");
    assert_eq!(lines[at + 3], "+ ");
    assert_eq!(lines[at + 4], "  on:");
    assert_eq!(lines[at + 5], "    push:");
    assert!(
        out.contains(
            "Left .github/workflows/oughta.yml as it is (`oughta init --ci-setup github` replaces it).\n"
        ),
        "{out}"
    );
}

// ---------------------------------------------------------------------------------------------
// What the pages teach

// ---------------------------------------------------------------------------------------------
// Packaging
