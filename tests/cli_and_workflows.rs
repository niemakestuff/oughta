//! How the command line answers a missing command, --version, --help and errors; the order init
//! works in; the fields inside an audit log; the CI and release workflows; and what the agents
//! and triage pages point at.

mod common;

use std::path::Path;

use common::{assert_has, file, output, read, root, write};

/// `oughta help TOPIC`'s output.
fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help", topic]);
    assert_eq!(code, 0, "{err}");
    out
}

const COMMANDS: [&str; 7] = ["init", "run", "drill", "status", "lock", "history", "help"];

// ---------------------------------------------------------------------------------------------
// The command line

#[test]
fn no_command_prints_the_help() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &[]);
    let (_, help, _) = output(dir.path(), &["--help"]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(out, "", "nothing on standard output");
    assert_eq!(err.trim_end(), help.trim_end());
}

#[test]
fn version_on_every_command() {
    let dir = tempfile::tempdir().unwrap();
    let (code, top, _) = output(dir.path(), &["--version"]);
    assert_eq!(code, 0);
    assert_eq!(top, format!("oughta {}\n", env!("CARGO_PKG_VERSION")));
    for command in COMMANDS {
        for flag in ["--version", "-V"] {
            let (code, out, err) = output(dir.path(), &[command, flag]);
            assert_eq!(
                (code, out.as_str()),
                (0, top.as_str()),
                "{command} {flag}: {err}"
            );
        }
    }
    assert!(!dir.path().join(".oughta").exists(), "nothing created");
}

#[test]
fn commands_listed_in_workflow_order() {
    let dir = tempfile::tempdir().unwrap();
    let (_, long, _) = output(dir.path(), &["--help"]);
    let listed: Vec<&str> = long
        .split("Commands:\n")
        .nth(1)
        .unwrap()
        .lines()
        .take_while(|l| !l.is_empty())
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(listed, COMMANDS, "oughta --help");
    let index = help_index();
    let indexed: Vec<&str> = index
        .split("## Commands\n\n")
        .nth(1)
        .unwrap()
        .lines()
        .take_while(|l| l.starts_with("- `"))
        .map(|l| l[3..].split('`').next().unwrap())
        .collect();
    assert_eq!(indexed, COMMANDS, "oughta help");
}

fn help_index() -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, _) = output(dir.path(), &["help"]);
    assert_eq!(code, 0);
    out
}

/// The line of `oughta COMMAND --help` describing `flag`.
fn flag_line(command: &str, flag: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, _) = output(dir.path(), &[command, "--help"]);
    assert_eq!(code, 0);
    out.lines()
        .find(|l| l.split_whitespace().any(|w| w == flag))
        .unwrap_or_else(|| panic!("oughta {command} --help has no {flag}:\n{out}"))
        .to_string()
}

#[test]
fn flag_help_shows_values_and_defaults() {
    for command in ["run", "drill", "status", "history"] {
        let line = flag_line(command, "--format");
        assert!(
            line.ends_with("[default: human] [possible values: human, json]"),
            "{command}: {line}"
        );
    }
    let line = flag_line("history", "-n");
    assert!(line.contains("[default: 20]"), "{line}");
    let line = flag_line("init", "--agents-md");
    assert!(line.ends_with("[possible values: yes, no]"), "{line}");
    let line = flag_line("init", "--ci-setup");
    assert!(line.ends_with("[possible values: github, none]"), "{line}");
    for command in ["run", "drill"] {
        let line = flag_line(command, "--drift");
        assert!(
            line.contains("Allowed: MISSING, STALE, MODIFIED"),
            "{command}: {line}"
        );
    }
}

#[test]
fn drift_flag_repeats_add_up() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app.yaml",
        "intent: app\n\nbuilt:\n  intent: built\n  when: always\n\nplanned:\n  intent: planned\n  when: always\n  wip: true\n\nother:\n  intent: other\n  when: always\n",
    );
    write(p, ".oughta/rigs/other/rig.star", common::PASSING_RIG);
    common::lock(p, &["other"]);
    let (code, joined, err) = output(p, &["status", "--drift", "missing,wip", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let (code, repeated, err) = output(
        p,
        &[
            "status", "--drift", "missing", "--drift", "wip", "--format", "json",
        ],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(repeated, joined);
    for name in ["\"built\"", "\"planned\""] {
        assert!(repeated.contains(name), "{name}: {repeated}");
    }
    assert!(!repeated.contains("\"other\""), "{repeated}");
    for bad in ["", "missing,", ",missing"] {
        let (code, out, err) = output(p, &["status", "--drift", bad]);
        assert_eq!((code, out.as_str()), (2, ""), "--drift {bad:?}: {err}");
        assert!(err.starts_with("error: "), "--drift {bad:?}: {err}");
    }
}

#[test]
fn errors_print_on_standard_error() {
    let dir = tempfile::tempdir().unwrap();
    let cases: [&[&str]; 6] = [
        &["run"],
        &["drill"],
        &["status"],
        &["lock"],
        &["history"],
        &["help", "nope"],
    ];
    for args in cases {
        let (code, out, err) = output(dir.path(), args);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out, "", "{args:?}: nothing on standard output");
        assert_eq!(err.lines().count(), 1, "{args:?}: {err}");
        let code = if args[0] == "help" { "E0105" } else { "E0101" };
        assert!(err.starts_with(&format!("{code}: ")), "{args:?}: {err}");
    }
}

// ---------------------------------------------------------------------------------------------
// oughta init

#[test]
fn init_creates_folders_before_checking_the_lock() {
    for lock in [
        "<<<<<<< HEAD\nversion: 1\noughts: {}\n=======\n>>>>>>> other\n",
        "version: 1\noughts:\n  x:\n    intent_hash: nope\n",
        "version: 999\noughts: {}\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, ".oughta/oughta.lock", lock);
        std::fs::remove_dir_all(p.join(".oughta/shared")).unwrap();
        std::fs::remove_file(p.join(".oughta/.gitignore")).unwrap();
        let (code, out, err) = output(p, &["init", "--agents-md", "yes", "--ci-setup", "github"]);
        assert_eq!(code, 2, "{lock}: {err}");
        assert_eq!(
            out,
            "Created .oughta/shared/\nCreated .oughta/.gitignore (keeps rig state and run.lock out of git)\n",
            "{lock}"
        );
        assert!(err.starts_with("E050"), "{err}");
        assert!(p.join(".oughta/shared").is_dir());
        assert!(read(p, ".oughta/.gitignore").contains("rigs/*/state/"));
        assert!(!p.join("AGENTS.md").exists(), "no AGENTS.md");
        assert!(!p.join(".github").exists(), "no workflow");
        assert_eq!(read(p, ".oughta/oughta.lock"), lock, "the lock untouched");
    }
}

#[test]
fn init_unmatched_markers_refused_only_when_writing() {
    for (text, state) in [
        ("x\n<!-- oughta:end -->\n", "no oughta section"),
        (
            "<!-- oughta:start -->\nold\n",
            "the oughta section is out of date",
        ),
        (
            "<!-- oughta:end -->\n<!-- oughta:start -->\nold\n",
            "the oughta section is out of date",
        ),
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, out, err) = output(p, &["init"]);
        assert_eq!(code, 0, "{text}: {err}");
        let line =
            format!("AGENTS.md: {state}; left as it is (`oughta init --agents-md yes` writes it).");
        assert!(out.lines().any(|l| l == line), "{text}: {out}");
        let (code, _, err) = output(p, &["init", "--agents-md", "no"]);
        assert_eq!(code, 0, "{text}: {err}");
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
        let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
        assert_eq!(code, 2);
        assert!(err.starts_with("E0802: "), "{err}");
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
    }
}

#[test]
fn init_new_project_refuses_unmatched_markers() {
    for text in [
        "<!-- oughta:start -->\nold\n",
        "x\n<!-- oughta:end -->\n",
        "<!-- oughta:end -->\n<!-- oughta:start -->\nold\n",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, out, err) = output(p, &["init"]);
        assert_eq!(code, 2, "{text}: {out}");
        assert!(err.starts_with("E0802: "), "{text}: {err}");
        assert_eq!(
            out,
            "Created oughts/\nCreated .oughta/\nCreated .oughta/rigs/\nCreated .oughta/shared/\nCreated .oughta/audits/\nCreated .oughta/.gitignore (keeps rig state and run.lock out of git)\n",
            "{text}: nothing about CI"
        );
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
        assert!(!p.join(".github").exists(), "no workflow");
    }
}

const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

#[test]
fn init_empty_agents_md_gets_only_the_section() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "");
    let (code, out, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert_eq!(
        out.lines().next(),
        Some("Added the oughta section in AGENTS.md."),
        "{out}"
    );
    // One holding only a byte order mark, as some Windows editors save an empty file, is empty
    // too: it keeps its mark, with no blank line after it.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "\u{feff}");
    let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(p, "AGENTS.md"), format!("\u{feff}{SECTION}\n"));
}

const HINT: &str = "Agents that read a different file (for example CLAUDE.md) won't see it: point that file at AGENTS.md, for example with a CLAUDE.md symlink.";

#[test]
fn init_agent_files_hint_wording() {
    let fresh = tempfile::tempdir().unwrap();
    let defaulted = tempfile::tempdir().unwrap();
    let mine = tempfile::tempdir().unwrap();
    write(mine.path(), "AGENTS.md", "# Mine\n");
    let outdated = tempfile::tempdir().unwrap();
    write(
        outdated.path(),
        "AGENTS.md",
        "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n",
    );
    let yes: &[&str] = &["init", "--agents-md", "yes"];
    let cases: [(&Path, &[&str], &str); 4] = [
        (
            fresh.path(),
            yes,
            "Created AGENTS.md with the oughta section.",
        ),
        (
            defaulted.path(),
            &["init"],
            "Created AGENTS.md with the oughta section (the default; `oughta init --agents-md no` skips it).",
        ),
        (mine.path(), yes, "Added the oughta section in AGENTS.md."),
        (
            outdated.path(),
            yes,
            "Updated the oughta section in AGENTS.md.",
        ),
    ];
    for (dir, args, done) in cases {
        let (code, out, err) = output(dir, args);
        assert_eq!(code, 0, "{err}");
        let lines: Vec<&str> = out.lines().collect();
        let at = lines
            .iter()
            .position(|l| *l == done)
            .unwrap_or_else(|| panic!("no {done:?}: {out}"));
        assert_eq!(lines.get(at + 1), Some(&HINT), "{out}");
        assert_eq!(out.matches(HINT).count(), 1, "{out}");
        // Now current: left alone, with any answer.
        for args in [yes, &["init", "--agents-md", "no"], &["init"]] {
            let (code, out, err) = output(dir, args);
            assert_eq!(code, 0, "{err}");
            assert!(!out.contains("CLAUDE.md"), "{args:?}: {out}");
        }
    }
    // Skipped, then left as it is.
    let skipped = tempfile::tempdir().unwrap();
    for args in [&["init", "--agents-md", "no"][..], &["init"]] {
        let (code, out, err) = output(skipped.path(), args);
        assert_eq!(code, 0, "{err}");
        assert!(!out.contains("CLAUDE.md"), "{args:?}: {out}");
    }
}

// ---------------------------------------------------------------------------------------------
// Audit logs

const NAME: &str = "20261217T084700Z-k3f9.yaml";

/// A valid log with one new finding (id 1) and no optional fields.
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

/// `oughta status` on a project holding the log `text`: (exit code, stderr).
fn check_log(text: &str) -> (i32, String) {
    let dir = common::project();
    write(dir.path(), &format!(".oughta/audits/{NAME}"), text);
    let (code, _, err) = output(dir.path(), &["status"]);
    (code, err.trim_end().to_string())
}

fn assert_e0601(text: &str, field: &str) {
    let (code, err) = check_log(text);
    assert_eq!(code, 2, "{err}");
    assert!(err.starts_with("E0601: "), "{err}");
    assert!(err.contains(&format!("`{field}`")), "want {field}: {err}");
}

#[test]
fn audit_nested_fields_exact() {
    assert_eq!(check_log(LOG).0, 0, "the base log is valid");
    // Finding 1 resolves finding 2 of the same log.
    let full = LOG
        .replace(
            "  harness: Claude Code\n",
            "  harness: Claude Code\n  reasoning_effort: high\n  subagents: none\n",
        )
        .replace(
            "    status: new\n",
            "    status: resolved\n    earlier: 20261217T084700Z-k3f9#2\n",
        )
        + "  - id: 2\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n";
    let (code, err) = check_log(&full);
    assert_eq!(code, 0, "the optional fields are allowed: {err}");
    let entry = "{ intent_hash: a, when_hash: b, rig_hash: c }";
    let cases = [
        // agent
        (
            LOG.replace(
                "  harness: Claude Code\n",
                "  harness: Claude Code\n  host: x\n",
            ),
            "host",
        ),
        (LOG.replace("  model: claude-opus-5-5\n", ""), "model"),
        (LOG.replace("  harness: Claude Code\n", ""), "harness"),
        // an entry under oughts
        (
            LOG.replace(
                entry,
                "{ intent_hash: a, when_hash: b, rig_hash: c, path: x }",
            ),
            "path",
        ),
        (
            LOG.replace(entry, "{ intent_hash: a, when_hash: b }"),
            "rig_hash",
        ),
        (
            LOG.replace(entry, "{ when_hash: b, rig_hash: c }"),
            "intent_hash",
        ),
        (
            LOG.replace(entry, "{ intent_hash: a, rig_hash: c }"),
            "when_hash",
        ),
        // a finding
        (
            LOG.replace("    kind: OK\n", "    kind: OK\n    severity: low\n"),
            "severity",
        ),
        (LOG.replace("    ought: login_rate_limited\n", ""), "ought"),
        (
            LOG.replace("    evidence: Checks every part of the intent.\n", ""),
            "evidence",
        ),
        (
            LOG.replace("    suggested_fix: \"\"\n", ""),
            "suggested_fix",
        ),
        (LOG.replace("    status: new\n", ""), "status"),
        (LOG.replace("  - id: 1\n    ought:", "  - ought:"), "id"),
        (LOG.replace("    kind: OK\n", ""), "kind"),
    ];
    for (text, field) in cases {
        assert_e0601(&text, field);
    }
}

#[test]
fn audit_finding_ids_whole_numbers() {
    let zero = LOG.replace("  - id: 1", "  - id: 0");
    assert_eq!(check_log(&zero).0, 0, "0 is an id");
    for id in ["-1", "1.5", "one"] {
        assert_e0601(&LOG.replace("  - id: 1", &format!("  - id: {id}")), "id");
    }
}

// ---------------------------------------------------------------------------------------------
// Workflows

/// The text of `.github/workflows/ci.yml`'s job `name`, up to the next job.
fn ci_job(name: &str) -> String {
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

#[test]
fn ci_matrix_never_cancels() {
    assert_has(
        "ci.yml's test job",
        &ci_job("test"),
        &[
            "fail-fast: false",
            "os: [ubuntu-latest, macos-latest, windows-latest]",
            "runs-on: ${{ matrix.os }}",
        ],
    );
    // Lint checks every target from one Linux job: clippy only checks, so it needs no other runner.
    assert_has(
        "ci.yml's lint job",
        &ci_job("lint"),
        &[
            "runs-on: ubuntu-latest",
            "--target x86_64-apple-darwin",
            "--target x86_64-pc-windows-msvc",
        ],
    );
}

/// Where `job`'s first cargo step starts.
fn first_cargo_step(job: &str) -> usize {
    job.find("run: cargo ").expect("a cargo step")
}

/// The jobs of a workflow: each job's name and its lines.
fn workflow_jobs(workflow: &str) -> Vec<(String, String)> {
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

#[test]
fn ci_uses_the_pinned_toolchain() {
    let install = "- run: rustup show active-toolchain || rustup toolchain install\n";
    // What runs cargo: a command line calling cargo, dist and release-plz (which call it), and
    // the repository's own actions that run cargo.
    let mut cargo_steps = vec![
        "dist build".to_string(),
        "uses: release-plz/action".to_string(),
    ];
    for action in std::fs::read_dir(root().join(".github/actions")).unwrap() {
        let action = action.unwrap().file_name().into_string().unwrap();
        let text = file(&format!(".github/actions/{action}/action.yml"));
        assert!(
            !text.contains("rustup"),
            "the {action} action installs a toolchain: the job that uses it does"
        );
        if text.contains("cargo ") {
            cargo_steps.push(format!("uses: ./.github/actions/{action}\n"));
        }
    }
    let mut checked = Vec::new();
    for workflow in std::fs::read_dir(root().join(".github/workflows")).unwrap() {
        let workflow = workflow.unwrap().file_name().into_string().unwrap();
        let text = file(&format!(".github/workflows/{workflow}"));
        for own in [
            "rust-toolchain@",
            "toolchain:",
            "rustup default",
            "rustup override",
            "+stable",
            "+nightly",
        ] {
            assert!(
                !text.contains(own),
                "{workflow} names its own Rust version: {own}"
            );
        }
        for (name, job) in workflow_jobs(&text) {
            let calls = job.match_indices("cargo ").map(|(at, _)| at).find(|&at| {
                let line = &job[job[..at].rfind('\n').map_or(0, |n| n + 1)..at];
                !line.trim_start().starts_with('#')
                    && !line.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-')
            });
            let Some(first) = cargo_steps
                .iter()
                .filter_map(|s| job.find(s.as_str()))
                .chain(calls)
                .min()
            else {
                continue;
            };
            let at = job.find(install).unwrap_or_else(|| {
                panic!("{workflow}'s {name} job runs cargo without installing the pinned toolchain")
            });
            assert!(
                at < first,
                "{workflow}'s {name} job installs the toolchain after its first cargo step"
            );
            checked.push(format!("{workflow} {name}"));
        }
    }
    checked.sort();
    // Every job that builds, tests, packages or publishes the crate was found.
    for job in [
        "ci.yml lint",
        "ci.yml test",
        "release-plz.yml release-plz",
        "release.yml build",
        "release.yml global",
        "release.yml publish",
        "release.yml smoke",
        "release.yml smoke-macos",
    ] {
        assert!(
            checked.iter().any(|c| c == job),
            "{job} not checked: {checked:?}"
        );
    }
    assert!(file("rust-toolchain.toml").contains("channel = "));
}

#[test]
fn ci_reuses_builds() {
    let lint = ci_job("lint");
    let test = ci_job("test");
    assert_has(
        "ci.yml's lint job",
        &lint,
        &["cargo fmt --check", "cargo clippy"],
    );
    for (name, job) in [("lint", &lint), ("test", &test)] {
        let cache = "      - uses: Swatinem/rust-cache@v2
        with:
          save-if: ${{ github.ref == 'refs/heads/main' }}
";
        let at = job
            .find(cache)
            .unwrap_or_else(|| panic!("ci.yml's {name} job restores the build cache"));
        assert!(
            at < first_cargo_step(job),
            "{name}: the cache is restored before the first cargo step"
        );
    }
    assert!(!test.contains("cargo fmt") && !test.contains("cargo clippy"));
    assert_has(
        "ci.yml's test job",
        &test,
        &[
            "        id: oughta
        uses: actions/cache@v4
        with:
          path: ${{ runner.temp }}/oughta
          key: oughta-v0.1.0-${{ runner.os }}-${{ runner.arch }}
",
            "        if: steps.oughta.outputs.cache-hit != 'true'
",
            "--tag v0.1.0 --locked --root",
        ],
    );
}

#[test]
fn release_plz_runs_one_at_a_time() {
    let workflow = file(".github/workflows/release-plz.yml");
    assert_has(
        "release-plz.yml",
        &workflow,
        &["    concurrency:\n      group: release-plz\n      cancel-in-progress: false\n"],
    );
    let tag = workflow
        .find("command: release\n")
        .expect("release-plz.yml tags");
    let pr = workflow
        .find("command: release-pr\n")
        .expect("release-plz.yml opens the release PR");
    assert!(tag < pr, "tags before opening the release PR");
}

#[test]
fn agent_feedback_form_title_and_label() {
    let form = file(".github/ISSUE_TEMPLATE/agent-feedback.yml");
    let head: Vec<&str> = form.lines().take(4).collect();
    assert_eq!(
        head,
        [
            "name: Agent feedback",
            "description: A bug or friction in oughta, reported by an agent (oughta help feedback).",
            "title: \"[agent feedback] \"",
            "labels: [\"agent-feedback\"]",
        ]
    );
    assert_has(
        "oughta help feedback",
        &help("feedback"),
        &["https://github.com/niemakestuff/oughta/issues/new?template=agent-feedback.yml"],
    );
}

#[test]
fn release_runs_on_version_tags() {
    let release = file(".github/workflows/release.yml");
    let on = release
        .split("\non:\n")
        .nth(1)
        .and_then(|t| t.split("\n\n").next())
        .expect("release.yml has an on: block");
    // No `*` after the patch number: a filter must match the whole tag, so v1.2.3-rc.1 doesn't
    // start a release.
    assert_eq!(on, "  push:\n    tags: [\"v[0-9]+.[0-9]+.[0-9]+\"]");
}

#[test]
fn release_pins_cargo_dist() {
    let release = file(".github/workflows/release.yml");
    let set: Vec<&str> = release
        .lines()
        .filter_map(|l| l.trim().strip_prefix("DIST_VERSION:"))
        .map(|v| v.trim().trim_matches('"'))
        .collect();
    assert_eq!(set.len(), 1, "release.yml sets DIST_VERSION once: {set:?}");
    let version = set[0];
    let pinned = file("dist-workspace.toml")
        .lines()
        .find_map(|l| l.trim().strip_prefix("cargo-dist-version = "))
        .expect("dist-workspace.toml sets cargo-dist-version")
        .trim_matches('"')
        .to_string();
    assert_eq!(
        version, pinned,
        "release.yml's DIST_VERSION is dist-workspace.toml's cargo-dist-version"
    );
    let parts: Vec<&str> = version.split('.').collect();
    assert!(
        parts.len() == 3 && parts.iter().all(|p| p.parse::<u32>().is_ok()),
        "DIST_VERSION is an exact version: {version}"
    );
    let installs: Vec<&str> = release
        .lines()
        .filter(|l| l.contains("cargo install cargo-dist"))
        .collect();
    assert!(installs.len() >= 2, "every job that builds installs dist");
    for line in installs {
        assert!(
            line.ends_with("cargo install cargo-dist --version \"$DIST_VERSION\" --locked"),
            "{line}"
        );
    }
}

#[test]
fn every_package_is_dual_licensed() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "\"name\": \"@oughta/$NPM_PLATFORM\", \"version\": \"$VERSION\", \"license\": \"MIT OR Apache-2.0\"",
        ],
    );
    // Each platform package carries both license files next to its binary.
    let copied = release
        .find("cp LICENSE-MIT LICENSE-APACHE THIRD-PARTY-LICENSES.txt out/npm/\n")
        .expect("the platform package gets the license files");
    let packed = release.find("(cd out/npm && npm pack").expect("npm pack");
    assert!(
        copied < packed,
        "the license files are copied after npm pack"
    );
    assert!(
        release.contains(
            "\"files\": [\"bin/$EXE\", \"LICENSE-MIT\", \"LICENSE-APACHE\", \"THIRD-PARTY-LICENSES.txt\"]"
        ),
        "the platform package doesn't ship the license files"
    );
    // Each wheel declares the license as an SPDX expression and carries both files in
    // .dist-info/licenses, named by License-File and listed in RECORD.
    let entries = common::release_wheel("oughta");
    let metadata = common::wheel_text(&entries, "oughta-1.2.3.dist-info/METADATA");
    let headers: Vec<&str> = metadata
        .split_once("\n\n")
        .map_or(metadata.as_str(), |(h, _)| h)
        .lines()
        .collect();
    for needed in [
        "Metadata-Version: 2.4",
        "License-Expression: MIT OR Apache-2.0",
        "License-File: LICENSE-MIT",
        "License-File: LICENSE-APACHE",
    ] {
        assert!(
            headers.contains(&needed),
            "METADATA lacks {needed}: {headers:?}"
        );
    }
    assert!(
        !headers.iter().any(|h| h.starts_with("License: ")),
        "METADATA has both License and License-Expression: {headers:?}"
    );
    for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let packed =
            common::wheel_text(&entries, &format!("oughta-1.2.3.dist-info/licenses/{name}"));
        assert_eq!(packed, read(root(), name), "{name} in the wheel");
    }
    common::assert_wheel_record(&entries);
}

#[test]
fn npm_platform_packages_match_one_system() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "EXE=oughta; case \"$TARGET\" in *windows*) EXE=oughta.exe ;; esac",
            "OS=\"${NPM_PLATFORM%-*}\"; CPU=\"${NPM_PLATFORM#*-}\"",
            "\"os\": [\"$OS\"], \"cpu\": [\"$CPU\"]",
            "\"files\": [\"bin/$EXE\", \"LICENSE-MIT\", \"LICENSE-APACHE\", \"THIRD-PARTY-LICENSES.txt\"]",
        ],
    );
    // The package.json the workflow writes, with its shell variables filled in, is valid JSON.
    let start = release
        .find("cat > out/npm/package.json <<JSON\n")
        .expect("the platform package.json")
        + "cat > out/npm/package.json <<JSON\n".len();
    let end = start
        + release[start..]
            .find("\n          JSON\n")
            .expect("its end");
    let json = release[start..end]
        .replace("$NPM_PLATFORM", "linux-x64")
        .replace("$VERSION", "1.2.3")
        .replace("$OS", "linux")
        .replace("$CPU", "x64")
        .replace("$EXE", "oughta");
    let package: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}:\n{json}"));
    assert_eq!(package["name"], "@oughta/linux-x64");
    assert_eq!(package["os"], serde_json::json!(["linux"]));
    assert_eq!(package["cpu"], serde_json::json!(["x64"]));
    assert_eq!(
        package["files"],
        serde_json::json!([
            "bin/oughta",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "THIRD-PARTY-LICENSES.txt"
        ])
    );
    // Yarn Plug'n'Play keeps a package zipped unless it asks to be unpacked, and a zipped binary
    // can't start.
    assert_eq!(package["preferUnplugged"], true, "{json}");
    // Each target's npm platform is npm's own os-cpu name for it.
    for (target, platform) in [
        ("x86_64-unknown-linux-musl", "linux-x64"),
        ("aarch64-unknown-linux-musl", "linux-arm64"),
        ("x86_64-apple-darwin", "darwin-x64"),
        ("aarch64-apple-darwin", "darwin-arm64"),
        ("x86_64-pc-windows-msvc", "win32-x64"),
        ("aarch64-pc-windows-msvc", "win32-arm64"),
    ] {
        let entry = format!("target: {target}, os: ");
        let line = release
            .lines()
            .find(|l| l.contains(&entry))
            .unwrap_or_else(|| panic!("no build for {target}"));
        assert!(line.contains(&format!("npm: {platform},")), "{line}");
        assert!(
            file("npm/package.json").contains(&format!("\"@oughta/{platform}\"")),
            "the launcher depends on @oughta/{platform}"
        );
    }
}

#[test]
fn npm_smoke_installs_the_runners_platform_package() {
    // npm refuses (EBADPLATFORM) to install a package whose os or cpu isn't the runner's, so
    // installing every built tarball fails on every system.
    let smoke = &file(".github/actions/smoke/action.yml");
    assert_has(
        "the smoke action",
        smoke,
        &[
            "PLATFORM=$(node -p 'process.platform + \"-\" + process.arch')",
            "npm install \"../artifacts/out/oughta-$VERSION.tgz\" \"../artifacts/out/oughta-$PLATFORM-$VERSION.tgz\" --no-save --ignore-scripts",
        ],
    );
    assert!(
        !smoke.contains("oughta-*.tgz"),
        "the smoke job installs every platform package"
    );
}

#[test]
fn github_release_uploads_only_files() {
    // dist leaves each archive's staging directory in target/distrib, and gh release upload
    // fails on a directory.
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "find artifacts/target/distrib -maxdepth 1 -type f -exec gh release upload \"$GITHUB_REF_NAME\" --clobber {} +",
        ],
    );
    assert!(
        !release.contains("artifacts/target/distrib/*"),
        "release.yml uploads target/distrib's directories"
    );
}

#[test]
fn workflows_use_no_retired_runners() {
    // GitHub retired these hosted images: a job asking for one never runs.
    for label in [
        "macos-13",
        "macos-13-large",
        "macos-12-xlarge",
        "macos-10.15",
        "ubuntu-20.04",
        "ubuntu-16.04",
        "windows-2019",
        "windows-2012-r2",
    ] {
        assert!(retired_runner(label), "{label}");
    }
    for label in [
        "macos-14",
        "macos-15-intel",
        "macos-latest",
        "ubuntu-22.04",
        "ubuntu-24.04-arm",
        "windows-2022",
        "windows-11-arm",
        "windows-latest",
    ] {
        assert!(!retired_runner(label), "{label}");
    }
    let mut workflows = 0;
    for entry in std::fs::read_dir(root().join(".github/workflows")).unwrap() {
        let path = entry.unwrap().path();
        let workflow = std::fs::read_to_string(&path).unwrap();
        workflows += 1;
        for word in workflow.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.')) {
            assert!(!retired_runner(word), "{} runs on {word}", path.display());
        }
    }
    assert!(workflows >= 3, "found {workflows} workflows");
}

/// Whether `label` names a hosted runner image GitHub has retired: macOS 13 and older, Ubuntu
/// 20.04 and older, Windows Server 2019 and older, with any suffix (macos-13-xlarge).
fn retired_runner(label: &str) -> bool {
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

// ---------------------------------------------------------------------------------------------
// The agents and triage pages

#[test]
fn help_agents_points_at_glossary_and_cookbook() {
    let text = help("agents");
    let topics = text
        .split("\n## Topics\n")
        .nth(1)
        .expect("help agents has a Topics section");
    assert!(!topics.contains("\n## "), "Topics is the last section");
    assert_has(
        "help agents' Topics",
        topics,
        &[
            "`oughta help guide/glossary`",
            "`oughta help cookbook/NAME`",
            "`rust_code`, `machine`, `sensor`, `native_tests`, `meta_ought`, `pinning`, `invoking`, `slow_ought`, `manual_check`, `model_judge`",
            "`oughta help`: every command, topic and error code.",
        ],
    );
}

#[test]
fn help_triage_lists_error_causes() {
    let text = help("triage");
    let error = text
        .split("**`ERROR`**")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .expect("help triage explains ERROR");
    assert_has(
        "help triage's ERROR",
        error,
        &[
            "A runtime error or `fail()` in the rig",
            "Reading `.value` of an `Err` result, or `.error` of an `Ok`",
            "cues have 1 second, probes their `timeout_in_ms` (default 60000), drills 5 seconds per ought",
            "A required environment variable that isn't set",
            "`boundary modified during the run`",
        ],
    );
}

#[test]
fn help_triage_explains_what_isnt_a_verdict() {
    let text = help("triage");
    let not = text
        .split("\n## Not a verdict\n")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .expect("help triage has Not a verdict");
    assert_has(
        "help triage's Not a verdict",
        not,
        &[
            "**Drift**",
            "**`no reading under the current rig`**",
            "`oughta run NAME --skip-cue`",
            "**`being read by another run`**",
            "**`DRILL FAIL`**",
        ],
    );
    let table = text
        .split("\n## Deciding who is wrong\n")
        .nth(1)
        .expect("help triage has Deciding who is wrong");
    assert_has(
        "help triage's table",
        table,
        &[
            "| Finding | Action |",
            "| The subject breaks the intent |",
            "| The rig checks less, more or something else than the intent |",
            "| The intent is ambiguous or no longer what the human wants |",
            "| The environment",
        ],
    );
}
