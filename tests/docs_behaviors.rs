//! What `oughta help`, `oughta init` and audit-log validation do, what the docs teach, and
//! how oughta is packaged.

mod common;

use common::{assert_has, file, markdown_files, oughta, output, read, root, write};

/// `oughta help TOPIC`'s output.
fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help", topic]);
    assert_eq!(code, 0, "oughta help {topic}: {err}");
    out
}

fn assert_in_order(name: &str, text: &str, phrases: &[&str]) {
    let mut from = 0;
    for phrase in phrases {
        match text[from..].find(phrase) {
            Some(at) => from += at + phrase.len(),
            None => panic!("{name}: `{phrase}` missing or out of order"),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// oughta help

#[test]
fn help_index_lists_commands_topics_and_codes() {
    let text = help_index();
    assert!(
        text.starts_with("# oughta help\n\nRun `oughta help TOPIC` for any of these. Agents: start with `oughta help agents`.\n\n## Commands\n\n"),
        "{text}"
    );
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        ["## Commands", "## Topics", "## Error codes", "## Feedback"]
    );
    let section = |title: &str| -> Vec<String> {
        let start = text.find(&format!("## {title}\n")).unwrap();
        text[start..]
            .lines()
            .skip(1)
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| l.starts_with("- `"))
            .map(str::to_string)
            .collect()
    };
    // Every command, with the first line of its description.
    let dir = tempfile::tempdir().unwrap();
    let mut commands = Vec::new();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let (_, long, _) = output(dir.path(), &[command, "--help"]);
        let about = long.lines().next().unwrap().to_string();
        commands.push(format!("- `{command}`: {about}"));
    }
    assert_eq!(section("Commands"), commands);
    // Every page in docs/ except the error pages, by path, with its title.
    let mut pages = Vec::new();
    markdown_files(&root().join("docs"), &mut pages);
    let mut topics: Vec<(String, String)> = pages
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(root().join("docs")).unwrap();
            let name = rel.to_string_lossy().replace('\\', "/");
            let name = name.strip_suffix(".md").unwrap().to_string();
            let title = std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_string();
            (name, title)
        })
        .filter(|(name, _)| !name.starts_with("errors/"))
        .collect();
    topics.sort();
    let expected: Vec<String> = topics
        .iter()
        .map(|(name, title)| format!("- `{name}`: {title}"))
        .collect();
    assert_eq!(section("Topics"), expected);
    assert_has(
        "oughta help",
        &text,
        &["Every error starts with a code, for example `E0203`. `oughta help E0203` explains it."],
    );
    assert!(
        text.ends_with("## Feedback\n\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n"),
        "{text}"
    );
}

fn help_index() -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help"]);
    assert_eq!(code, 0, "{err}");
    out
}

#[test]
fn help_command_prints_its_cli_help() {
    let dir = tempfile::tempdir().unwrap();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let (_, short, _) = output(dir.path(), &[command, "--help"]);
        let text = help(command);
        let block = text
            .strip_prefix(&format!("# oughta {command}\n\n```\n"))
            .and_then(|t| t.strip_suffix("```\n"))
            .unwrap_or_else(|| panic!("oughta help {command}:\n{text}"));
        // The description, the usage as `oughta COMMAND`, and every option with its text.
        assert_eq!(block.lines().next(), short.lines().next(), "{command}");
        assert!(
            block.contains(&format!("\nUsage: oughta {command}")),
            "{block}"
        );
        for line in short.lines().filter(|l| l.trim_start().starts_with('-')) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let flags: Vec<&str> = words
                .iter()
                .take_while(|w| w.starts_with('-') || w.starts_with('<'))
                .copied()
                .collect();
            if flags.contains(&"--version") {
                continue;
            }
            let description = words[flags.len()..].join(" ");
            let description = description.split(" [").next().unwrap();
            assert!(
                block.contains(&format!("{}\n", flags.join(" "))),
                "{command}: {line}\n{block}"
            );
            assert!(block.contains(description), "{command}: {line}\n{block}");
        }
    }
}

#[test]
fn help_error_codes_in_any_case() {
    for code in ["E0101", "E0601", "E0802"] {
        let page = std::fs::read_to_string(root().join(format!("docs/errors/{code}.md"))).unwrap();
        assert_eq!(help(code), page, "oughta help {code}");
        assert_eq!(help(&code.to_lowercase()), page, "oughta help {code}");
    }
}

#[test]
fn help_unknown_topic_is_e0105() {
    let dir = tempfile::tempdir().unwrap();
    for topic in ["nope", "e9999", "guide", "agents.md", "é123", "E012é"] {
        let (code, out, err) = output(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "oughta help {topic}");
        assert!(out.is_empty(), "{out}");
        assert_eq!(
            err.trim_end(),
            format!("E0105: unknown help topic `{topic}`. Run `oughta help` to list the topics")
        );
    }
}

#[test]
fn help_needs_no_project() {
    let empty = tempfile::tempdir().unwrap();
    let broken = tempfile::tempdir().unwrap();
    let p = broken.path();
    write(p, ".oughta/oughta.lock", "<<<<<<< HEAD\n");
    write(p, "oughts/a.yaml", "intent: [\n");
    write(p, ".oughta/audits/bad.yaml", "nope: 1\n");
    oughta(p).arg("status").assert().code(2);
    for dir in [empty.path(), p] {
        for args in [
            &["help"][..],
            &["help", "agents"],
            &["help", "E0601"],
            &["help", "run"],
        ] {
            let (code, out, err) = output(dir, args);
            assert_eq!(code, 0, "oughta {args:?}: {err}");
            assert!(!out.is_empty());
        }
    }
}

#[test]
fn docs_changes_rebuild_the_binary() {
    assert!(
        file("build.rs").contains("println!(\"cargo:rerun-if-changed=docs\");"),
        "build.rs doesn't rebuild on changes in docs/"
    );
    assert!(file("src/help.rs").contains("include_dir!(\"$CARGO_MANIFEST_DIR/docs\")"));
}

// ---------------------------------------------------------------------------------------------
// Audit logs

const NAME: &str = "20261217T084700Z-k3f9.yaml";
const EARLIER: &str = "20261102T031500Z-m81q.yaml";

/// A valid log, started at 2026-12-17T08:47:00Z, with one new finding (id 1), and no
/// optional fields.
const LOG: &str = "kind: formal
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
  login_rate_limited: { intent_hash: a, when_hash: b, rig_hash: c }
summary: Nothing to fix.
findings:
  - id: 1
    ought: login_rate_limited
    kind: OK
    status: new
    evidence: Checks every part of the intent.
    suggested_fix: \"\"
";

/// `LOG`, started at 2026-11-02T03:15:00Z.
fn earlier_log() -> String {
    LOG.replace("2026-12-17T08:47:00Z", "2026-11-02T03:15:00Z")
        .replace("2026-12-17T09:12:41Z", "2026-11-02T03:20:00Z")
}

/// A project holding the audit logs `(file name, text)`.
fn with_logs(logs: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    for (name, text) in logs {
        write(dir.path(), &format!(".oughta/audits/{name}"), text);
    }
    dir
}

/// `oughta status` on a project holding the audit logs: (exit code, stderr).
fn check_logs(logs: &[(&str, &str)]) -> (i32, String) {
    let dir = with_logs(logs);
    let (code, _, err) = output(dir.path(), &["status"]);
    (code, err.trim_end().to_string())
}

fn assert_valid(logs: &[(&str, &str)]) {
    let (code, err) = check_logs(logs);
    assert_eq!(code, 0, "{err}");
}

/// The logs are refused with exactly this error.
fn assert_error(logs: &[(&str, &str)], message: &str) {
    let (code, err) = check_logs(logs);
    assert_eq!(code, 2, "{err}");
    assert_eq!(err, message);
}

/// The logs are refused with `code`, and the message contains every phrase.
fn assert_code(logs: &[(&str, &str)], code: &str, phrases: &[&str]) {
    let (exit, err) = check_logs(logs);
    assert_eq!(exit, 2, "{err}");
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert_has("the error", &err, phrases);
}

#[test]
fn audit_logs_are_yaml_files_in_audits() {
    let dir = common::project();
    std::fs::remove_dir_all(dir.path().join(".oughta/audits")).unwrap();
    oughta(dir.path()).arg("status").assert().success();
    let bad = "not: an audit log\n";
    assert_valid(&[
        (NAME, LOG),
        ("notes.txt", bad),
        ("20261217T084700Z-aaaa.yml", bad),
        ("README.md", bad),
        ("old/20261217T084700Z-bbbb.yaml", bad),
    ]);
    assert_code(&[("20261217T084700Z-aaaa.yaml", bad)], "E0601", &[]);
}

#[test]
fn audit_e0601_names_file_line_and_field() {
    let file = format!(".oughta/audits/{NAME}");
    let cases = [
        // An unknown field, with its line.
        (LOG.replace("summary:", "extra: 1\nsummary:"), "extra", true),
        // A missing field.
        (
            LOG.replace("summary: Nothing to fix.\n", ""),
            "summary",
            false,
        ),
        // A value of the wrong type.
        (
            LOG.replace("scope: [billing]", "scope: billing"),
            "scope",
            true,
        ),
        (LOG.replace("  - id: 1", "  - id: one"), "id", true),
        // An empty value where a string goes.
        (
            LOG.replace("evidence: Checks every part of the intent.", "evidence:"),
            "evidence",
            true,
        ),
        // Invalid YAML and a duplicate key.
        (
            LOG.replace("summary: Nothing", "summary: [Nothing"),
            "",
            true,
        ),
        (
            LOG.replace("finished: true", "finished: true\nfinished: true"),
            "finished",
            true,
        ),
        // An empty log.
        (String::new(), "unexpected end of file", false),
    ];
    for (text, field, has_line) in cases {
        let (code, err) = check_logs(&[(NAME, &text)]);
        assert_eq!(code, 2, "{err}");
        let prefix = format!("E0601: {file}");
        assert!(err.starts_with(&prefix), "{err}");
        let rest = &err[prefix.len()..];
        if has_line {
            let line: String = rest
                .trim_start_matches(':')
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            assert!(
                rest.starts_with(':') && !line.is_empty(),
                "no line number: {err}"
            );
        }
        assert!(err.contains(": not a valid audit log: "), "{err}");
        assert!(err.contains(field), "want {field}: {err}");
        // The position is given once, before the message.
        let message = err.split(": not a valid audit log: ").nth(1).unwrap();
        assert!(
            !message.contains("line") && !message.contains("column"),
            "{err}"
        );
        // Written for the log's author, not in the parser's Rust terms.
        for rust in ["Option<", "u64", "deserialize", "DuplicateKeyPolicy"] {
            assert!(!message.contains(rust), "{err}");
        }
        assert!(
            err.ends_with(". Fix it; `oughta help audit` lists the fields"),
            "{err}"
        );
    }
}

#[test]
fn audit_booleans_are_strict() {
    for value in ["yes", "no", "on", "off", "y", "1"] {
        let text = LOG.replace("finished: true", &format!("finished: {value}"));
        assert_code(&[(NAME, &text)], "E0601", &[NAME, "finished"]);
    }
}

#[test]
fn audit_kinds_and_statuses_exact() {
    for kind in ["formal", "quick"] {
        assert_valid(&[(NAME, &LOG.replace("kind: formal", &format!("kind: {kind}")))]);
    }
    for kind in [
        "OK",
        "WEAKER THAN INTENT",
        "STRICTER THAN INTENT",
        "CAN'T FAIL",
        "CUE MISSES CASES",
        "CONTRACT VIOLATION",
        "INTENT UNCLEAR",
        "INSUFFICIENT CHILDREN",
        "UNRELATED CHILD",
        "UNRECORDED DECISION",
    ] {
        assert_valid(&[(NAME, &LOG.replace("kind: OK", &format!("kind: {kind}")))]);
    }
    let earlier = earlier_log();
    for status in ["still_open", "resolved"] {
        let text = LOG.replace(
            "status: new",
            &format!("status: {status}\n    earlier: 20261102T031500Z-m81q#1"),
        );
        assert_valid(&[(EARLIER, &earlier), (NAME, &text)]);
    }
    for (from, to) in [
        ("kind: formal", "kind: casual"),
        ("kind: formal", "kind: Formal"),
        ("kind: OK", "kind: ok"),
        ("kind: OK", "kind: WEAKER_THAN_INTENT"),
        ("kind: OK", "kind: FINE"),
        ("status: new", "status: open"),
        ("status: new", "status: still-open"),
    ] {
        let wrong = to.split(": ").nth(1).unwrap();
        assert_code(&[(NAME, &LOG.replace(from, to))], "E0601", &[NAME, wrong]);
    }
}

#[test]
fn audit_environment_has_three_fields() {
    for extra in ["hostname: box", "user: me", "path: /usr/bin"] {
        let text = LOG.replace("os: linux", &format!("os: linux, {extra}"));
        let field = extra.split(':').next().unwrap();
        assert_code(&[(NAME, &text)], "E0601", &[NAME, field]);
    }
    for missing in ["os: linux, ", "architecture: x86_64, "] {
        let field = missing.split(':').next().unwrap();
        assert_code(
            &[(NAME, &LOG.replace(missing, ""))],
            "E0601",
            &[NAME, field],
        );
    }
}

#[test]
fn audit_optional_fields_and_nullable_commit() {
    // Every optional field present.
    let full = LOG
        .replace(
            "initiated_by:",
            "reason: before the 2.0 release\ninitiated_by:",
        )
        .replace(
            "harness: Claude Code",
            "harness: Claude Code\n  reasoning_effort: high\n  subagents: none",
        )
        .replace("findings:", "notes: \"\"\nfindings:")
        .replace(
            "finished: true",
            "finished: false\nunfinished_reason: ran out of time",
        );
    assert_valid(&[(NAME, &full)]);
    // `commit` may be null, but not left out.
    assert_valid(&[(NAME, &LOG.replace("commit: 4f2a9c1e", "commit: null"))]);
    assert_valid(&[(NAME, &LOG.replace("commit: 4f2a9c1e", "commit: ~"))]);
    assert_code(
        &[(NAME, &LOG.replace("commit: 4f2a9c1e\n", ""))],
        "E0601",
        &[NAME, "commit"],
    );
    // Every other field is required.
    for field in [
        "kind:",
        "scope:",
        "initiated_by:",
        "  model:",
        "  harness:",
        "ended_at:",
        "finished:",
        "summary:",
        "    ought:",
        "    evidence:",
        "    suggested_fix:",
    ] {
        let text: String = LOG
            .lines()
            .filter(|l| !l.starts_with(field))
            .map(|l| format!("{l}\n"))
            .collect();
        let name = field.trim().trim_end_matches(':');
        assert_code(&[(NAME, &text)], "E0601", &[NAME, name]);
    }
    // The same for fields whose value spans lines, and a finding's id, kind and status.
    let without = |key: &str| -> String {
        let mut lines = LOG.lines().peekable();
        let mut text = String::new();
        while let Some(l) = lines.next() {
            if l.starts_with(key) {
                // Its nested lines go too.
                while lines.peek().is_some_and(|n| n.starts_with("  ")) {
                    lines.next();
                }
            } else {
                text.push_str(&format!("{l}\n"));
            }
        }
        text
    };
    for (name, text) in [
        ("started_at", without("started_at:")),
        ("environment", without("environment:")),
        ("oughts", without("oughts:")),
        ("findings", without("findings:")),
        ("id", LOG.replace("  - id: 1\n    ought:", "  - ought:")),
        ("kind", LOG.replace("    kind: OK\n", "")),
        ("status", LOG.replace("    status: new\n", "")),
    ] {
        assert_ne!(text, LOG, "{name}");
        assert_code(&[(NAME, &text)], "E0601", &[NAME, &format!("`{name}`")]);
    }
}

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
fn audit_e0603_started_at_matches_the_name() {
    assert_error(
        &[("20261217T084701Z-k3f9.yaml", LOG)],
        "E0603: .oughta/audits/20261217T084701Z-k3f9.yaml: `started_at` is 2026-12-17T08:47:00Z, but the file name says another time. Rename the file to `20261217T084700Z-` plus its four characters and `.yaml`",
    );
    let text = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:47:00.900Z");
    assert_valid(&[(NAME, &text)]);
}

#[test]
fn audit_e0604_times_are_timestamps() {
    for (field, from, to) in [
        ("started_at", "2026-12-17T08:47:00Z", "2026-12-17"),
        ("started_at", "2026-12-17T08:47:00Z", "2026-12-17T08:47:00"),
        ("ended_at", "2026-12-17T09:12:41Z", "yesterday"),
    ] {
        assert_error(
            &[(NAME, &LOG.replace(from, to))],
            &format!(
                "E0604: .oughta/audits/{NAME}: `{field}` must be a time with a time zone, like `2026-12-17T08:47:00Z`; fix the value"
            ),
        );
    }
    // The same instant with an offset.
    let text = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T09:47:00+01:00");
    assert_valid(&[(NAME, &text)]);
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
fn audit_e0605_unfinished_reason_iff_unfinished() {
    let file = format!(".oughta/audits/{NAME}");
    assert_error(
        &[(NAME, &LOG.replace("finished: true", "finished: false"))],
        &format!(
            "E0605: {file}: `finished` is false, so `unfinished_reason` is required: say why the audit stopped"
        ),
    );
    assert_error(
        &[(
            NAME,
            &LOG.replace("finished: true", "finished: true\nunfinished_reason: none"),
        )],
        &format!("E0605: {file}: `finished` is true, so remove `unfinished_reason`"),
    );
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

#[test]
fn audit_e0607_earlier_points_at_a_finding() {
    let file = format!(".oughta/audits/{NAME}");
    let earlier = earlier_log();
    let refer = |reference: &str| {
        LOG.replace(
            "status: new",
            &format!("status: still_open\n    earlier: {reference}"),
        )
    };
    assert_valid(&[
        (EARLIER, &earlier),
        (NAME, &refer("20261102T031500Z-m81q#1")),
    ]);
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &refer("20261102T031500Z-zzzz#1")),
        ],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261102T031500Z-zzzz#1, but there's no audit log with that ID. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &refer("20261102T031500Z-m81q#2")),
        ],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261102T031500Z-m81q#2, but that audit log has no finding with that id. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // An earlier finding can't be in a log that started later.
    let back = earlier.replace(
        "status: new",
        "status: still_open\n    earlier: 20261217T084700Z-k3f9#1",
    );
    assert_error(
        &[(EARLIER, &back), (NAME, LOG)],
        &format!(
            "E0607: .oughta/audits/{EARLIER}: finding 1: `earlier` is 20261217T084700Z-k3f9#1, but that audit log started later than this one. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // A finding can't be its own earlier finding.
    let itself = LOG.replace(
        "status: new",
        "status: resolved\n    earlier: 20261217T084700Z-k3f9#1",
    );
    assert_error(
        &[(NAME, &itself)],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261217T084700Z-k3f9#1, but that's this finding itself. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // A finding may refer to another finding of its own log.
    let own = LOG.replace("  - id: 1", "  - id: 2\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n  - id: 1");
    let own = own.replacen(
        "status: new\n    evidence: Checks",
        "status: resolved\n    earlier: 20261217T084700Z-k3f9#2\n    evidence: Checks",
        1,
    );
    assert_valid(&[(NAME, &own)]);
}

#[test]
fn audit_e0608_finding_ids_unique_per_log() {
    let twice = LOG.replace(
        "  - id: 1",
        "  - id: 1\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n  - id: 1",
    );
    assert_error(
        &[(NAME, &twice)],
        &format!(
            "E0608: .oughta/audits/{NAME}: two findings have `id` 1. Give each finding of a log its own id"
        ),
    );
    // Different logs may use the same ids.
    assert_valid(&[(EARLIER, &earlier_log()), (NAME, LOG)]);
}

#[test]
fn audit_first_invalid_log_by_name() {
    let unknown_field = |text: &str| text.replace("summary:", "extra: 1\nsummary:");
    // Two invalid logs: the error is about the first by file name.
    assert_code(
        &[
            (NAME, &LOG.replace("finished: true", "finished: false")),
            (EARLIER, &unknown_field(&earlier_log())),
        ],
        "E0601",
        &[EARLIER],
    );
    // References are resolved only once every log is valid on its own.
    let dangling = earlier_log().replace(
        "status: new",
        "status: resolved\n    earlier: 20261001T000000Z-zzzz#1",
    );
    assert_code(
        &[(EARLIER, &dangling), (NAME, &unknown_field(LOG))],
        "E0601",
        &[NAME],
    );
}

/// The example logs in `oughta help audit` and `oughta help E0601`, with the earlier finding
/// they refer to.
#[test]
fn audit_examples_in_docs_are_valid() {
    for (page, topic) in [
        ("docs/audit.md", "audit"),
        ("docs/errors/E0601.md", "E0601"),
    ] {
        let text = file(page);
        let start = text.find("```yaml\n").unwrap() + "```yaml\n".len();
        let example = &text[start..start + text[start..].find("```").unwrap()];
        assert!(
            example.contains("started_at: 2026-12-17T08:47:00Z"),
            "{topic}"
        );
        let earlier = earlier_log().replace("  - id: 1", "  - id: 2");
        assert_valid(&[(EARLIER, &earlier), (NAME, example)]);
    }
}

// ---------------------------------------------------------------------------------------------
// oughta init

const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

const WORKFLOW: &str = ".github/workflows/oughta.yml";

#[test]
fn init_prints_one_line_per_change() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(
        dir.path(),
        &["init", "--agents-md", "yes", "--ci-setup", "github"],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "Created oughts/",
            "Created .oughta/",
            "Created .oughta/rigs/",
            "Created .oughta/shared/",
            "Created .oughta/audits/",
            "Created .oughta/.gitignore (keeps rig state and run.lock out of git)",
            "Created AGENTS.md with the oughta section.",
            "Agents that read a different file (for example CLAUDE.md) won't see it: point that file at AGENTS.md, for example with a CLAUDE.md symlink.",
            "Created .github/workflows/oughta.yml: on every push and pull request it runs `oughta drill` on Linux, macOS and Windows.",
            "Existing tests or docs? Ask your agent to move them into oughta.",
        ]
    );
    // Nothing left to do: only the migration line.
    let (_, again, _) = output(
        dir.path(),
        &["init", "--agents-md", "yes", "--ci-setup", "github"],
    );
    assert_eq!(
        again,
        "Existing tests or docs? Ask your agent to move them into oughta.\n"
    );
}

#[test]
fn init_e0801_names_the_outer_project() {
    let dir = common::project();
    for (sub, shown) in [("a", ".."), ("a/b", "../..")] {
        let path = dir.path().join(sub);
        std::fs::create_dir_all(&path).unwrap();
        let (code, out, err) = output(&path, &["init"]);
        assert_eq!(code, 2);
        assert!(out.is_empty(), "{out}");
        assert_eq!(
            err.trim_end(),
            format!(
                "E0801: already inside the oughta project at `{shown}`; a nested project would take over commands run from this folder. Create it from a terminal, where `oughta init` asks first"
            )
        );
        assert!(!path.join(".oughta").exists());
        assert!(!path.join("oughts").exists());
    }
}

#[test]
fn init_e0802_on_unmatched_markers() {
    for text in [
        "<!-- oughta:start -->\nno end\n",
        "no start\n<!-- oughta:end -->\n",
        "<!-- oughta:end -->\nbackwards\n<!-- oughta:start -->\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
        assert_eq!(code, 2, "{text}");
        assert_eq!(
            err.trim_end(),
            "E0802: AGENTS.md has an unmatched oughta marker: `<!-- oughta:start -->` and `<!-- oughta:end -->` must both be there, in that order. Fix or remove them, then run `oughta init` again"
        );
        assert_eq!(read(p, "AGENTS.md"), text);
    }
}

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
fn init_appends_missing_gitignore_lines() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".oughta/.gitignore", "custom\n  run.lock  ");
    let (_, out, _) = output(p, &["init"]);
    assert!(
        out.contains("Updated .oughta/.gitignore (keeps rig state and run.lock out of git)\n"),
        "{out}"
    );
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\n  run.lock  \nrigs/*/state/\n"
    );
    let (_, out, _) = output(p, &["init"]);
    assert!(!out.contains(".gitignore"), "{out}");

    // A CRLF file stays CRLF.
    write(p, ".oughta/.gitignore", "custom\r\nrun.lock");
    output(p, &["init"]);
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\r\nrun.lock\r\nrigs/*/state/\r\n"
    );

    // A leading byte order mark, as some Windows editors write, hides no line.
    let marked = "\u{feff}rigs/*/state/\nrun.lock\n";
    write(p, ".oughta/.gitignore", marked);
    let (_, out, _) = output(p, &["init"]);
    assert!(!out.contains(".gitignore"), "{out}");
    assert_eq!(read(p, ".oughta/.gitignore"), marked);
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

#[test]
fn init_works_with_a_broken_spec() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: [\n");
    oughta(p).arg("status").assert().code(2);
    let (code, out, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("the oughta section"), "{out}");
    assert!(!out.contains("Existing tests or docs?"), "{out}");
}

// ---------------------------------------------------------------------------------------------
// What the pages teach

#[test]
fn help_agents_teaches_recording_decisions() {
    let text = help("agents");
    assert_in_order(
        "oughta help agents",
        &text,
        &[
            "## Record the decisions others must follow",
            "record it as an ought in the same change",
            "under an abstract ought such as `architecture`",
            "Their probes check the code's structure",
            "Before you build something, look for how it's already done.",
            "record the existing way as an ought before building on it",
            "Don't add a second way.",
            "Only the decision is an ought, not the reasoning.",
        ],
    );
}

#[test]
fn help_agents_says_what_done_means() {
    let text = help("agents");
    assert_has(
        "oughta help agents",
        &text,
        &[
            "`oughta run` and `oughta drill` exit 0 only if everything that counts is `PASS` or `DRILL PASS`.",
            "Drift, `FAIL`, `ERROR` and `UNKNOWN` all exit 1.",
            "There is no flag that relaxes this.",
            "Exit 0 is the only \"done\".",
            "Never hand-edit the lock or anything under `state/`.",
            "An ought with drift `OK` and verdict `PASS` is a checked fact. Anything else is a claim: verify it before relying on it.",
        ],
    );
}

#[test]
fn help_agents_invites_feedback() {
    let text = help("agents");
    let start = text
        .find("## Feedback on oughta")
        .expect("a feedback section");
    let section = &text[start..start + text[start..].find("\n## The two").unwrap()];
    assert_has(
        "the feedback section of oughta help agents",
        section,
        &[
            "an issue on `oughta`'s GitHub repository",
            "a bug, a confusing error or help text, friction in the workflow",
            "an idea for an improvement",
            "Note it when you hit it and offer it to the human at a natural pause",
            "you don't need to be asked",
            "`oughta help feedback`",
        ],
    );
}

#[test]
fn working_with_agents_guide_covers_roles() {
    let text = help("guide/working-with-agents");
    assert_in_order(
        "oughta help guide/working-with-agents",
        &text,
        &[
            "## How agents find it",
            "`oughta init` adds a short section to `AGENTS.md`",
            "built into the binary, so it always matches the installed version",
            "ships no agent skills or other agent-specific files",
            "## What the agent does",
            "## What the tool enforces",
            "can't be locked",
            "drift fails every run",
            "No flag relaxes this.",
            "is checked by audits, run by an agent that didn't build the rigs",
            "and by meta-oughts",
            "## What the human does",
            "Run `oughta init` once.",
            "Edit `oughts/` if a requirement is wrong",
            "Don't edit `.oughta/`",
            "ask the human before sending it (`oughta help feedback`)",
        ],
    );
}

#[test]
fn help_migrate_teaches_writing_and_done() {
    let text = help("migrate");
    assert_has(
        "oughta help migrate",
        &text,
        &[
            "A plan or design doc handed to you as the work needs no offer: it becomes oughts first, with these same steps.",
            "One concrete ought per checkable claim, with the same numbers and limits as the source.",
            "An ambiguous claim (\"exports are fast\") becomes a question for the human, or a measurable stand-in they confirm",
            "ask the human which is meant. Don't pick one silently.",
            "An area is migrated when its oughts are locked (drift `OK`).",
            "report each `FAIL` to the human",
            "Tell the human which areas are still WIP",
        ],
    );
}

#[test]
fn design_notes_open_with_their_decision() {
    let mut notes = Vec::new();
    markdown_files(&root().join("docs/design"), &mut notes);
    assert_eq!(notes.len(), 7);
    for note in notes {
        if note.file_stem().unwrap() == "principles" {
            continue;
        }
        let text = std::fs::read_to_string(&note)
            .unwrap()
            .replace("\r\n", "\n");
        let mut lines = text.lines();
        let title = lines.next().unwrap();
        assert!(title.starts_with("# Design note: "), "{}", note.display());
        assert_eq!(lines.next(), Some(""), "{}", note.display());
        let decision = lines.next().unwrap();
        assert!(
            decision.starts_with("**Decision.** ") && decision.len() > 20,
            "{} doesn't open with its decision",
            note.display()
        );
    }
}

#[test]
fn principles_note_lists_principles_and_non_goals() {
    let text = help("design/principles");
    assert_in_order(
        "oughta help design/principles",
        &text,
        &[
            "**What `oughta` is for.**",
            "**Who uses it.** Agents, not people.",
            "## Principles",
            "0. **Keep it simple. This outranks every other principle.**",
            "1. **Rigs are small Starlark programs, run by `oughta` itself.**",
            "2. **The spec is prose only.**",
            "3. **The tool doesn't schedule**",
            "4. **The tool doesn't call agents.**",
            "5. **Never silently trust a stale rig.**",
            "6. **Enforce, don't rely on discipline.**",
            "7. **Strict, with no escape hatches.**",
            "8. **A low-level tool.**",
            "## Simplicity",
            "**No configuration file.**",
            "## One behavior everywhere",
            "## Non-goals",
            "**No daemon, scheduler, watcher or built-in LLM integration.**",
            "**No guidance.**",
            "**No asynchronous or background probes**",
            "**No built-in performance thresholds.**",
            "**No running remotely or across machines.**",
            "**No persistence across machines.**",
        ],
    );
}

#[test]
fn cookbook_pages_show_their_projects_files() {
    let mut pages = Vec::new();
    markdown_files(&root().join("docs/cookbook"), &mut pages);
    assert_eq!(pages.len(), 10);
    for page in pages {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&page)
            .unwrap()
            .replace("\r\n", "\n");
        let project = root().join("examples/cookbook").join(&name);
        assert!(
            text.contains(&format!("Runnable project: `examples/cookbook/{name}/`")),
            "{name}: no runnable project"
        );
        assert!(
            text.contains(&format!("cd examples/cookbook/{name}\noughta drill\n")),
            "{name}: doesn't show how to drill it"
        );
        let (mut specs, mut rigs) = (0, 0);
        for block in text.split("```").skip(1).step_by(2) {
            let body = block.split_once('\n').map(|(_, b)| b).unwrap_or("");
            let Some((first, rest)) = body.split_once('\n') else {
                continue;
            };
            let Some(path) = first.strip_prefix("# ") else {
                continue;
            };
            if path.starts_with("oughts/") {
                specs += 1;
            } else if path.starts_with(".oughta/rigs/") {
                rigs += 1;
            } else {
                continue;
            }
            let actual = std::fs::read_to_string(project.join(path))
                .unwrap_or_else(|e| panic!("{name}: {path}: {e}"))
                .replace("\r\n", "\n");
            assert_eq!(
                rest, actual,
                "{name}: the page's {path} isn't the project's"
            );
        }
        assert!(specs > 0 && rigs > 0, "{name}: shows no spec or no rig");
    }
}

#[test]
fn readme_install_lists_every_channel() {
    let readme = file("README.md");
    assert_has(
        "README.md",
        &readme,
        &[
            "## Install\n\nThe same program, whichever way you install it:\n",
            "| **Rust** | `cargo install oughta` · `cargo binstall oughta` |\n",
            "| **Node** | `npm install -g oughta` · `npx oughta` |\n",
            "| **Python** | `pip install oughta` · `uv tool install oughta` · `uvx oughta` |\n",
            "| **Anything else** | Installers and archives for Linux, macOS and Windows on [GitHub Releases](https://github.com/niemakestuff/oughta/releases) |\n",
        ],
    );
}

#[test]
fn readme_quickstart_steps() {
    let readme = file("README.md");
    let start = readme.find("## Quickstart\n").unwrap();
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Quickstart",
        section,
        &[
            "1. Install (or ask your agent to): `cargo install oughta`",
            "2. In your project, run `oughta init`.",
            "3. Ask your agent for something that should stay true",
            "4. Run `oughta run`",
            "It exits non-zero when a rule fails.",
        ],
    );
    assert!(!section.contains("\n5. "));
    assert_has(
        "README.md",
        &readme,
        &[
            "Everything else is in `oughta help`, offline. [Issues and feedback](https://github.com/niemakestuff/oughta/issues).",
        ],
    );
}

#[test]
fn own_error_pages_open_with_code_and_title() {
    for code in [
        "E0601", "E0602", "E0603", "E0604", "E0605", "E0606", "E0607", "E0608", "E0609", "E0801",
        "E0802",
    ] {
        let text = file(&format!("docs/errors/{code}.md"));
        let title = text.lines().next().unwrap();
        let rest = title
            .strip_prefix(&format!("# {code}: "))
            .unwrap_or_else(|| panic!("{code}: {title}"));
        assert!(!rest.trim().is_empty(), "{code} has no title");
        assert!(
            text.lines().skip(1).any(|l| !l.trim().is_empty()),
            "{code} explains nothing"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Packaging

#[test]
fn dual_licensed_everywhere() {
    let manifest = file("Cargo.toml");
    assert!(manifest.contains("\nlicense = \"MIT OR Apache-2.0\"\n"));
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(npm["license"], "MIT OR Apache-2.0");
    let files = npm["files"].as_array().unwrap();
    for license in ["LICENSE-MIT", "LICENSE-APACHE"] {
        assert!(root().join(license).is_file(), "{license} missing");
        assert!(files.iter().any(|f| f == license), "npm ships no {license}");
    }
    assert!(file("LICENSE-MIT").contains("MIT License"));
    assert!(file("LICENSE-APACHE").contains("Apache License"));
    assert!(file("README.md").ends_with(
        "## License\n\nLicensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.\n"
    ));
}

#[test]
fn crate_package_leaves_out_project_files() {
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains(
            "
include = [\"/src/**\", \"/docs/**\", \"/build.rs\", \"/Cargo.toml\", \"/Cargo.lock\", \"/README.md\", \"/CHANGELOG.md\", \"/LICENSE-MIT\", \"/LICENSE-APACHE\"]
"
        ),
        "Cargo.toml include"
    );
    assert!(!manifest.contains("\nexclude = "));
    // What cargo would really publish: nothing but those, plus the two files cargo adds.
    let out = std::process::Command::new(env!("CARGO"))
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let listed = String::from_utf8_lossy(&out.stdout).replace('\\', "/");
    let mut tops: Vec<&str> = listed
        .lines()
        .map(|l| l.split('/').next().unwrap())
        .collect();
    tops.dedup();
    assert_eq!(
        tops,
        [
            ".cargo_vcs_info.json",
            "CHANGELOG.md",
            "Cargo.lock",
            "Cargo.toml",
            "Cargo.toml.orig",
            "LICENSE-APACHE",
            "LICENSE-MIT",
            "README.md",
            "build.rs",
            "docs",
            "src"
        ]
    );
}

#[test]
fn packages_name_the_repository() {
    let manifest = file("Cargo.toml");
    assert_has(
        "Cargo.toml",
        &manifest,
        &[
            "\nrepository = \"https://github.com/niemakestuff/oughta\"\n",
            "\nreadme = \"README.md\"\n",
            "\ncategories = [\"command-line-utilities\", \"development-tools::testing\"]\n",
        ],
    );
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(
        npm["repository"],
        serde_json::json!({ "type": "git", "url": "git+https://github.com/niemakestuff/oughta.git" })
    );
}

#[test]
fn release_builds_are_optimized() {
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains("[profile.release]\nlto = true\ncodegen-units = 1\nstrip = true\n"),
        "Cargo.toml release profile"
    );
}

#[test]
fn dev_builds_keep_only_line_tables() {
    let manifest = file("Cargo.toml");
    assert_has(
        "Cargo.toml",
        &manifest,
        &[
            "
[profile.dev]
debug = \"line-tables-only\"
",
            "
[profile.dev.package.\"*\"]
debug = false
",
        ],
    );
}

#[test]
fn dist_builds_with_the_release_profile() {
    // dist builds with `--profile dist`: without the profile, every release build fails.
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains("\n[profile.dist]\ninherits = \"release\"\n"),
        "Cargo.toml has no dist profile inheriting release"
    );
}

#[test]
fn dist_installs_into_cargo_home() {
    let dist = file("dist-workspace.toml");
    assert_has(
        "dist-workspace.toml",
        &dist,
        &[
            "\nci = \"github\"\n",
            "\nallow-dirty = [\"ci\"]\n",
            "\ninstall-path = \"CARGO_HOME\"\n",
            "\ninstall-updater = false\n",
        ],
    );
}

#[test]
fn npm_launcher_explains_failures() {
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            "console.error(`oughta: no prebuilt binary for ${key}. Install with: cargo install oughta`);\n  process.exit(1);",
            "`oughta: the package @oughta/${key} is missing. Reinstall without --no-optional / --omit=optional.`\n  );\n  process.exit(1);",
            "console.error(`oughta: couldn't run ${exe}: ${error.message}`);\n  process.exit(1);",
            // Ended by a signal, oughta has no exit code: 1 would say a check didn't pass.
            "child.on(\"exit\", (code, signal) =>
  process.exit(code === null ? 128 + os.constants.signals[signal] : code)
);",
        ],
    );
}

#[test]
fn npm_launcher_passes_on_signals() {
    // With spawnSync, a SIGTERM sent to node alone killed the launcher and left oughta running
    // on, writing readings from a run its caller had stopped.
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            "const child = spawn(exe, process.argv.slice(2), { stdio: \"inherit\" });",
            // On Windows, Ctrl-Break is SIGBREAK: unhandled, it ended the launcher at once while
            // oughta, which handles it, was still stopping.
            "for (const signal of [\"SIGINT\", \"SIGTERM\", \"SIGHUP\", \"SIGBREAK\"]) {\n  process.on(signal, () => {\n    if (process.platform !== \"win32\") child.kill(signal);\n  });\n}",
        ],
    );
    assert!(
        !launcher.contains("spawnSync"),
        "the launcher blocks on spawnSync"
    );
}

#[test]
fn npm_package_ships_four_files() {
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(
        npm["files"],
        serde_json::json!([
            "bin/oughta.js",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE"
        ])
    );
}

#[test]
fn agent_feedback_form_requires_the_draft_fields() {
    let form = file(".github/ISSUE_TEMPLATE/agent-feedback.yml");
    assert_has(
        "agent-feedback.yml",
        &form,
        &[
            "Include nothing from the user's project (intents, rig code, paths, output) unless reduced to a generic example.",
        ],
    );
    let fields: Vec<&str> = form.split("\n  - type: ").skip(1).collect();
    let mut ids = Vec::new();
    for field in &fields {
        let Some(id) = field.lines().find_map(|l| l.trim().strip_prefix("id: ")) else {
            continue;
        };
        assert!(field.contains("required: true"), "{id} isn't required");
        ids.push(id);
    }
    assert_eq!(
        ids,
        [
            "attempted",
            "happened",
            "expected",
            "version",
            "os",
            "reproduction"
        ]
    );
}
