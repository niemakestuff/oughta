//! What `oughta init` says, how the command line refuses what it can't do, the order audit logs
//! are checked in, the release and dependency policy, and what the guide and reference pages
//! teach.

mod common;

use std::path::Path;

use common::{assert_has, file, output, read, root, write};

/// `oughta ARGS` in `dir` succeeds; its stdout.
fn stdout(dir: &Path, args: &[&str]) -> String {
    let (code, out, err) = output(dir, args);
    assert_eq!(code, 0, "oughta {args:?}: {err}");
    out
}

/// `oughta help TOPIC`'s output.
fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    stdout(dir.path(), &["help", topic])
}

/// Fails unless `line` is in `text` and the next line is `next`.
fn assert_followed_by(text: &str, line: &str, next: &str) {
    let all: Vec<&str> = text.lines().collect();
    let at = all.iter().position(|l| *l == line);
    assert!(at.is_some(), "no line {line:?}:\n{text}");
    assert_eq!(
        all.get(at.unwrap() + 1).copied(),
        Some(next),
        "after {line:?}:\n{text}"
    );
}

/// The AGENTS.md section init writes, as this repository's AGENTS.md has it, plus a newline.
fn agents_section() -> String {
    let text = file("AGENTS.md");
    let start = text.find("<!-- oughta:start -->").unwrap();
    let end = text.find("<!-- oughta:end -->").unwrap() + "<!-- oughta:end -->".len();
    format!("{}\n", &text[start..end])
}

fn assert_lines(name: &str, text: &str, lines: &[&str]) {
    let all: Vec<&str> = text.lines().collect();
    let missing: Vec<&&str> = lines.iter().filter(|l| !all.contains(*l)).collect();
    assert!(
        missing.is_empty(),
        "{name} lacks the lines {missing:?}:\n{text}"
    );
}

// ---------------------------------------------------------------------------------------------
// oughta init

const WORKFLOW: &str = ".github/workflows/oughta.yml";
const HINT: &str = "Agents that read a different file (for example CLAUDE.md) won't see it: point that file at AGENTS.md, for example with a CLAUDE.md symlink.";
const OUTDATED: &str = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";

#[test]
fn init_agents_md_default_note() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "Created AGENTS.md with the oughta section (the default; `oughta init --agents-md no` skips it).",
            HINT,
        ],
    );
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
    // With the flag, there's no note.
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--agents-md", "yes"]);
    assert_lines(
        "init",
        &out,
        &["Created AGENTS.md with the oughta section."],
    );
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
}

#[test]
fn init_agents_md_no_says_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(
        dir.path(),
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    );
    assert_lines(
        "init",
        &out,
        &["AGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section)."],
    );
    assert!(!dir.path().join("AGENTS.md").exists());
    // Only when creating the project: a re-run with no says nothing about AGENTS.md.
    let out = stdout(dir.path(), &["init", "--agents-md", "no"]);
    assert!(!out.contains("AGENTS.md"), "{out}");
}

#[test]
fn init_agents_md_left_as_it_is() {
    let dir = common::project();
    let p = dir.path();
    let none =
        "AGENTS.md: no oughta section; left as it is (`oughta init --agents-md yes` writes it).";
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[none]);
    assert!(!p.join("AGENTS.md").exists());

    write(p, "AGENTS.md", "# Mine\n");
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[none]);
    assert_eq!(read(p, "AGENTS.md"), "# Mine\n");

    write(p, "AGENTS.md", OUTDATED);
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "AGENTS.md: the oughta section is out of date; left as it is (`oughta init --agents-md yes` writes it).",
        ],
    );
    assert_eq!(read(p, "AGENTS.md"), OUTDATED);
}

#[test]
fn init_agents_md_added_or_updated() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\n");
    let out = stdout(p, &["init", "--agents-md", "yes"]);
    assert_followed_by(&out, "Added the oughta section in AGENTS.md.", HINT);

    write(p, "AGENTS.md", OUTDATED);
    let out = stdout(p, &["init", "--agents-md", "yes"]);
    assert_followed_by(&out, "Updated the oughta section in AGENTS.md.", HINT);
}

#[test]
fn init_ci_not_set_up_lines() {
    let not_set_up =
        "CI: not set up (`oughta init --ci-setup github` adds a GitHub Actions workflow).";
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "CI: not set up, the default (`oughta init --ci-setup github` adds a GitHub Actions workflow).",
        ],
    );
    // A re-run without the flag says it again, without "the default".
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[not_set_up]);
    // A re-run with none says nothing about CI.
    let out = stdout(p, &["init", "--ci-setup", "none"]);
    assert!(!out.contains("CI"), "{out}");

    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--ci-setup", "none"]);
    assert_lines("init", &out, &[not_set_up]);
    assert!(!dir.path().join(WORKFLOW).exists());
}

#[test]
fn init_workflow_left_or_replaced() {
    let dir = common::project();
    let p = dir.path();
    stdout(p, &["init", "--ci-setup", "github"]);
    let template = read(p, WORKFLOW);
    let mine = template.replace("oughta drill", "oughta drill -v");
    let left =
        "Left .github/workflows/oughta.yml as it is (`oughta init --ci-setup github` replaces it).";
    for args in [&["init"][..], &["init", "--ci-setup", "none"][..]] {
        write(p, WORKFLOW, &mine);
        let out = stdout(p, args);
        assert_lines("init", &out, &[left]);
        assert_eq!(read(p, WORKFLOW), mine);
    }
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert_lines(
        "init",
        &out,
        &[
            "Replaced .github/workflows/oughta.yml: on every push and pull request it runs `oughta drill` on Linux, macOS and Windows.",
        ],
    );
    assert!(!out.contains("Left "), "{out}");
    assert_eq!(read(p, WORKFLOW), template);
}

#[test]
fn init_workflow_runs_every_system() {
    let dir = common::project();
    let p = dir.path();
    stdout(p, &["init", "--ci-setup", "github"]);
    let workflow = read(p, WORKFLOW);
    assert_has(
        "oughta.yml",
        &workflow,
        &[
            "    strategy:\n      fail-fast: false\n      matrix:\n        os: [ubuntu-latest, macos-latest, windows-latest]\n    runs-on: ${{ matrix.os }}\n",
            "      - uses: actions/checkout@v5\n",
        ],
    );
}

#[test]
fn init_completes_an_existing_nested_project() {
    let outer = common::project();
    let inner = outer.path().join("inner");
    std::fs::create_dir_all(inner.join(".oughta")).unwrap();
    let out = stdout(&inner, &["init", "--agents-md", "no", "--ci-setup", "none"]);
    assert_lines(
        "init",
        &out,
        &[
            "Created oughts/",
            "Created .oughta/rigs/",
            "Created .oughta/shared/",
            "Created .oughta/audits/",
            "Created .oughta/.gitignore (keeps rig state and run.lock out of git)",
        ],
    );
    assert!(inner.join("oughts").is_dir());
    assert_eq!(
        read(&inner, ".oughta/.gitignore"),
        "rigs/*/state/\nrun.lock\n"
    );
    // The outer project is untouched: it still has no inner rigs or oughts.
    assert!(!outer.path().join("oughts/inner").exists());
}

#[test]
fn init_flag_values_lowercase() {
    for (flag, value) in [
        ("--agents-md", "YES"),
        ("--agents-md", "y"),
        ("--ci-setup", "GitHub"),
        ("--ci-setup", "gitlab"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (code, out, err) = output(dir.path(), &["init", flag, value]);
        assert_eq!(code, 2, "{flag} {value}: {err}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.contains(&format!("invalid value '{value}' for '{flag}")),
            "{err}"
        );
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            0,
            "{flag} {value} created something"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// The command line

#[test]
fn help_topics_match_exactly() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [
        "AGENTS",
        "Agents",
        "Run",
        "RUN",
        "Guide/Glossary",
        "guide/Glossary",
        r"guide\glossary",
        "errors/E0105",
    ] {
        let (code, out, err) = output(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "help {topic}: {out}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.starts_with(&format!("E0105: unknown help topic `{topic}`")),
            "{err}"
        );
    }
    for topic in ["agents", "run", "guide/glossary", "e0105", "E0105"] {
        stdout(dir.path(), &["help", topic]);
    }
}

#[test]
fn help_index_sends_agents_to_help_agents() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["help"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[..3],
        [
            "# oughta help",
            "",
            "Run `oughta help TOPIC` for any of these. Agents: start with `oughta help agents`."
        ]
    );
}

#[test]
fn usage_errors_are_plain_text() {
    let dir = common::project();
    for (args, wrong, flag) in [
        (
            &["run", "--format", "json", "--drift", "bogus"][..],
            "bogus",
            "--drift <LIST>",
        ),
        (
            &["drill", "--format", "json", "--drift", "nope"][..],
            "nope",
            "--drift <LIST>",
        ),
        (
            &["status", "--format", "json", "--depth", "x"][..],
            "x",
            "--depth <N>",
        ),
        (
            &["history", "--format", "json", "-n", "many"][..],
            "many",
            "-n <N>",
        ),
    ] {
        let (code, out, err) = output(dir.path(), args);
        assert_eq!(code, 2, "{args:?}: {err}");
        assert!(out.is_empty(), "{args:?} printed {out}");
        assert!(
            err.starts_with(&format!("error: invalid value '{wrong}' for '{flag}'")),
            "{err}"
        );
    }
    // The allowed values are listed.
    let (_, _, err) = output(dir.path(), &["run", "--drift", "bogus"]);
    assert!(
        err.contains("[possible values: OK, WIP, MISSING, STALE, MODIFIED, BROKEN, ORPHAN]"),
        "{err}"
    );
}

#[test]
fn error_pages_titled_with_their_code() {
    let mut pages = 0;
    for entry in std::fs::read_dir(root().join("docs/errors")).unwrap() {
        let path = entry.unwrap().path();
        let code = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = file(&format!("docs/errors/{code}.md"));
        let mut lines = text.lines();
        let first = lines.next().unwrap_or("");
        let title = first
            .strip_prefix(&format!("# {code}: "))
            .unwrap_or_else(|| panic!("{code}.md opens with `{first}`"));
        assert!(!title.trim().is_empty(), "{code}.md has no title");
        assert_eq!(
            lines.next(),
            Some(""),
            "{code}.md: no blank line after the title"
        );
        assert!(
            lines.any(|l| !l.trim().is_empty()),
            "{code}.md explains nothing"
        );
        pages += 1;
    }
    assert!(pages > 0);
}

/// A project with the concrete ought `nested` (when: always) whose rig has the top-level lines
/// `top`, then a probe whose body is `body` followed by `return Verdict.Pass`.
fn nested_project(top: &str, body: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/deep.yaml",
        "intent: Deep.\n\nnested:\n  intent: Nested.\n  when: always\n",
    );
    let rig = format!(
        "{top}def probe(ctx: Context) -> Verdict:\n{body}    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    );
    write(p, ".oughta/rigs/nested/rig.star", &rig);
    dir
}

/// `    x = [[...]]`: one indentation level plus `count` open brackets.
fn brackets(count: usize) -> String {
    format!("    x = {}{}\n", "[".repeat(count), "]".repeat(count))
}

/// `oughta status`'s line for `nested`.
fn nested_status(p: &Path) -> String {
    let out = stdout(p, &["status"]);
    out.lines()
        .find(|l| l.contains(" nested "))
        .unwrap_or_else(|| panic!("no line for nested:\n{out}"))
        .to_string()
}

const TOO_DEEP: &str = "nested more than 100 levels deep (open brackets and indentation together); flatten it with helper functions or variables";

#[test]
fn rig_nesting_limit_is_100_levels() {
    // 100 levels (one indentation level and 99 brackets) loads, locks and reads.
    let dir = nested_project("", &brackets(99));
    let p = dir.path();
    let (code, out, err) = output(p, &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = output(p, &["run"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("✓ PASS     nested"), "{out}");

    // 101 levels from brackets is BROKEN, naming the file and line.
    let dir = nested_project("", &brackets(100));
    let line = nested_status(dir.path());
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with(&format!(".oughta/rigs/nested/rig.star:2: {TOO_DEEP}")),
        "{line}"
    );

    // Indentation counts too: the probe's body and 100 nested blocks.
    let mut body = String::new();
    for level in 1..=100 {
        body.push_str(&format!("{}if True:\n", "    ".repeat(level)));
    }
    body.push_str(&format!("{}x = 1\n", "    ".repeat(101)));
    let dir = nested_project("", &body);
    let line = nested_status(dir.path());
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(line.contains(TOO_DEEP), "{line}");

    // Brackets in strings and comments don't count.
    let deep = "(".repeat(200);
    let body = format!("    x = \"{deep}\"  # {deep}\n    y = '''\n{deep}\n'''\n");
    let dir = nested_project("", &body);
    let (code, out, err) = output(dir.path(), &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn deep_rig_is_broken_not_a_crash() {
    let depth = 100_000;
    let dir = nested_project("", &brackets(depth));
    let p = dir.path();
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(line.contains(TOO_DEEP), "{line}");
    let (code, out, err) = output(p, &["run", "--skip-cue", "--drift", "MISSING"]);
    assert_eq!(code, 1, "{out}{err}");
    let (code, out, err) = output(p, &["drill"]);
    assert_eq!(code, 1, "{out}{err}");

    // A loaded file is checked the same way.
    let dir = nested_project("load(\"lib/deep.star\", \"deep\")\n", "    x = deep\n");
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/nested/lib/deep.star",
        &format!("deep = {}{}\n", "[".repeat(depth), "]".repeat(depth)),
    );
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.contains(&format!(".oughta/rigs/nested/lib/deep.star:1: {TOO_DEEP}")),
        "{line}"
    );
}

const TOO_LONG: &str = "chains more than 1000 operators, calls, attribute reads or elifs; split it with helper functions or variables";

#[test]
fn long_chain_rig_is_broken_not_a_crash() {
    // 1000 links load, lock and read.
    let dir = nested_project(
        "",
        &format!(
            "    x = 1{}
",
            " + 1".repeat(999)
        ),
    );
    let p = dir.path();
    let (code, out, err) = output(p, &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = output(p, &["run"]);
    assert_eq!(code, 0, "{out}{err}");
    // 100000 of them, of any kind, are BROKEN, naming the file and line.
    let elifs = format!(
        "    if True:
        x = 0
{}",
        "    elif True:
        x = 1
"
        .repeat(100_000)
    );
    for body in [
        format!(
            "    x = 1{}
",
            " + 1".repeat(100_000)
        ),
        format!(
            "    x = {}1
",
            "- ".repeat(100_000)
        ),
        format!(
            "    x = ctx{}
",
            ".y".repeat(100_000)
        ),
        format!(
            "    x = str{}
",
            "(1)".repeat(100_000)
        ),
        elifs,
    ] {
        let dir = nested_project("", &body);
        let line = nested_status(dir.path());
        assert!(line.starts_with("! BROKEN"), "{line}");
        assert!(line.contains(".oughta/rigs/nested/rig.star:"), "{line}");
        assert!(line.contains(TOO_LONG), "{line}");
    }

    // A loaded file is checked the same way.
    let dir = nested_project("load(\"lib/long.star\", \"long\")\n", "    x = long\n");
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/nested/lib/long.star",
        &format!("long = 1{}\n", " + 1".repeat(100_000)),
    );
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.contains(&format!(".oughta/rigs/nested/lib/long.star:1: {TOO_LONG}")),
        "{line}"
    );
}

// ---------------------------------------------------------------------------------------------
// Audit logs

const NAME: &str = "20261217T084700Z-k3f9.yaml";

/// A valid log, started at 2026-12-17T08:47:00Z, with one new finding (id 1).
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

/// The error `oughta status` gives for one log named `name`.
fn audit_error(name: &str, text: &str) -> String {
    let dir = common::project();
    write(dir.path(), &format!(".oughta/audits/{name}"), text);
    let (code, _, err) = output(dir.path(), &["status"]);
    assert_eq!(code, 2, "{err}");
    err
}

fn assert_audit_code(name: &str, text: &str, code: &str, phrase: &str) {
    let err = audit_error(name, text);
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert!(err.contains(phrase), "want `{phrase}`: {err}");
}

#[test]
fn audit_checks_in_a_fixed_order() {
    let unfinished = LOG.replace("finished: true", "finished: false");
    let second = "  - id: 1\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n";
    // Not valid as a log, before the file name.
    assert_audit_code(
        "bad.yaml",
        &LOG.replace("summary:", "colour: red\nsummary:"),
        "E0601",
        "colour",
    );
    // The file name, before the times.
    assert_audit_code(
        "bad.yaml",
        &LOG.replace("2026-12-17T08:47:00Z", "yesterday"),
        "E0602",
        "bad.yaml",
    );
    // started_at, then ended_at, before the name's time.
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "soon")
            .replace("2026-12-17T09:12:41Z", "later"),
        "E0604",
        "`started_at`",
    );
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z")
            .replace("2026-12-17T09:12:41Z", "later"),
        "E0604",
        "`ended_at`",
    );
    // Then ended_at before started_at, before the name's time.
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z")
            .replace("2026-12-17T09:12:41Z", "2026-12-17T08:00:00Z"),
        "E0609",
        "`ended_at` is 2026-12-17T08:00:00Z",
    );
    // The name's time, before finished.
    assert_audit_code(
        NAME,
        &unfinished.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z"),
        "E0603",
        "2026-12-17T08:48:00Z",
    );
    // finished, before the findings.
    assert_audit_code(
        NAME,
        &format!("{unfinished}{second}"),
        "E0605",
        "unfinished_reason",
    );
    // Findings in order: a first finding's earlier before a second one's repeated id.
    let still_open = LOG.replace("status: new", "status: still_open");
    assert_audit_code(NAME, &format!("{still_open}{second}"), "E0606", "finding 1");
    // A repeated id before that finding's own earlier.
    let repeated = second.replace("status: new", "status: still_open");
    assert_audit_code(NAME, &format!("{LOG}{repeated}"), "E0608", "`id` 1");
}

// ---------------------------------------------------------------------------------------------
// Release and dependencies

#[test]
fn release_versions_come_from_the_tag() {
    let package: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(package["version"], "0.0.0");
    let optional = package["optionalDependencies"].as_object().unwrap();
    assert_eq!(optional.len(), 6);
    for (name, version) in optional {
        assert_eq!(version, "0.0.0", "{name}");
    }
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "VERSION=\"${GITHUB_REF_NAME#v}\"",
            // Platform packages and wheels.
            "\"name\": \"@oughta/$NPM_PLATFORM\", \"version\": \"$VERSION\"",
            "Version: \" + version",
            "wheel = f\"out/oughta-{version}-py3-none-{tags}.whl\"",
            // The launcher and its dependencies.
            "p.version = process.argv[1];",
            "for (const k of Object.keys(p.optionalDependencies)) p.optionalDependencies[k] = process.argv[1];",
        ],
    );
    // npm: every platform package before the launcher.
    let publish = &release[release.find("  publish:").expect("a publish job")..];
    let loop_line = publish
        .lines()
        .find(|l| l.trim_start().starts_with("for f in artifacts/out/oughta-"))
        .expect("the npm publish loop");
    let launcher = loop_line
        .find("oughta-\"$VERSION\".tgz")
        .expect("the launcher");
    for platform in ["oughta-linux-", "oughta-darwin-", "oughta-win32-"] {
        let at = loop_line
            .find(platform)
            .unwrap_or_else(|| panic!("{platform}"));
        assert!(at < launcher, "{platform} after the launcher");
    }
}

#[test]
fn release_publishing_credentials() {
    let release = file(".github/workflows/release.yml");
    let publish = &release[release.find("  publish:").expect("a publish job")..];
    assert_has(
        "release.yml publish",
        publish,
        &[
            "    environment: release\n",
            // npm takes trusted publishing from 11.5.1 on.
            "run: npm install -g npm@11",
            "npm publish \"$f\" --access public --provenance",
            "uv publish --trusted-publishing always",
            "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
        ],
    );
    assert!(release.contains("  id-token: write\n"));
    assert!(!release.to_lowercase().contains("pypi_token"));
    assert!(!release.contains("UV_PUBLISH_TOKEN"));
    assert!(!release.contains("NPM_TOKEN") && !release.contains("NODE_AUTH_TOKEN"));
}

#[test]
fn deny_policy() {
    let deny = file("deny.toml");
    assert_has(
        "deny.toml",
        &deny,
        &[
            "allow = [\"MIT\", \"Apache-2.0\", \"Apache-2.0 WITH LLVM-exception\", \"BSD-2-Clause\", \"BSD-3-Clause\", \"ISC\", \"Unicode-3.0\", \"Zlib\", \"Unlicense\", \"BSL-1.0\", \"CC0-1.0\", \"MPL-2.0\"]",
            "[bans]\nmultiple-versions = \"warn\"",
            "[advisories]\nyanked = \"deny\"",
        ],
    );
}

// ---------------------------------------------------------------------------------------------
// The guide and reference pages

#[test]
fn reference_drift_and_verdicts_page() {
    let text = help("reference/drift-and-verdicts");
    for drift in [
        "OK", "WIP", "MISSING", "STALE", "MODIFIED", "BROKEN", "ORPHAN",
    ] {
        assert!(text.contains(&format!("\n| `{drift}` | ")), "{drift} row");
    }
    for verdict in ["PASS", "FAIL", "UNKNOWN", "ERROR"] {
        assert!(
            text.contains(&format!("\n| `{verdict}` | ")),
            "{verdict} row"
        );
    }
    for exit in ["0", "1", "2", "3", "130"] {
        assert!(text.contains(&format!("\n| {exit} | ")), "exit {exit} row");
    }
    assert_has(
        "reference/drift-and-verdicts",
        &text,
        &[
            "| Drift | Condition | Needed action |",
            "the first of these is reported: `WIP`, `BROKEN`, `MISSING`, `STALE`, `MODIFIED`",
            "What counts, for each selected concrete ought",
            "nothing checked",
        ],
    );
}

#[test]
fn reference_spec_format_page() {
    let text = help("reference/spec-format");
    assert_has(
        "reference/spec-format",
        &text,
        &[
            "Every `*.yaml` file is an ought",
            "Every directory under `oughts/` is an abstract ought",
            "| `intent` | non-empty string | required |",
            "| `when` | non-empty string | required | must be absent |",
            "| `wip` | `true` or `false` | optional | optional |",
            "Names match `[a-z0-9_]+`.",
            "Names are unique across the whole spec",
            "`con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`",
            "trimming and collapsing internal whitespace",
            "## WIP",
            "## Order",
        ],
    );
}

#[test]
fn reference_lock_format_page() {
    let text = help("reference/lock-format");
    assert_has(
        "reference/lock-format",
        &text,
        &[
            "version: 1\noughts:\n  only_a_to_b:\n    intent_hash: ",
            "    when_hash: ",
            "    rig_hash: ",
            "The lock holds only hashes",
            "`.oughta/shared/`, then the rig folder, then the folders of every rig it loads",
            "in ought-name order",
            "Each group is sorted by path",
            "## Writing",
            "## Reading",
        ],
    );
}

#[test]
fn guide_oughts_and_prose_page() {
    let text = help("guide/oughts-and-prose");
    assert_has(
        "guide/oughts-and-prose",
        &text,
        &[
            "An ought with a `when` is **concrete**",
            "An ought without a `when` is **abstract**",
            "```yaml\n# oughts/",
            "The spec holds only three fields: `intent`",
            "Nothing in it says how to check",
            "Names are unique across the whole spec",
            "moving an ought to another file or directory changes nothing else",
        ],
    );
}

#[test]
fn guide_drift_and_locking_page() {
    let text = help("guide/drift-and-locking");
    for drift in [
        "OK", "WIP", "MISSING", "STALE", "MODIFIED", "BROKEN", "ORPHAN",
    ] {
        assert!(text.contains(&format!("\n| `{drift}` | ")), "{drift} row");
    }
    assert_has(
        "guide/drift-and-locking",
        &text,
        &[
            "Only `OK` oughts are read by default.",
            "`oughta lock` makes the lock match the spec and rigs.",
            "Locking means \"this rig matches this intent\", not \"it passes\".",
            "Reformatting prose doesn't cause drift",
            "Toggling `wip` doesn't make an ought `STALE`.",
            "Moving an ought to another file or directory changes nothing",
        ],
    );
}

#[test]
fn guide_cues_and_probes_page() {
    let text = help("guide/cues-and-probes");
    assert_has(
        "guide/cues-and-probes",
        &text,
        &[
            "- **Cue:**",
            "Fixed 1-second timeout.",
            "- **Probe:**",
            "Timeout `timeout_in_ms`, default 60000.",
            "- **Drill probe:**",
            "def main() -> Rig:",
            ".drill_probe(",
            "The cue keeps firing while the last verdict isn't `PASS`",
            "A reading gives `PASS`, `FAIL`, `UNKNOWN` or `ERROR`.",
            "A drill gives `DRILL PASS`, `DRILL FAIL`, or `ERROR`",
        ],
    );
}

#[test]
fn guide_rigs_and_shared_page() {
    let text = help("guide/rigs-and-shared");
    assert_has(
        "guide/rigs-and-shared",
        &text,
        &[
            "├── oughta.lock",
            "├── run.lock",
            "│       ├── rig.star",
            "│       └── state/",
            "├── audits/",
            "└── shared/",
            "`load()` paths start at the rig folder",
            "It's hashed into every rig",
            "load(\"rig:backups_fresh\", \"judge\")",
            "git-ignored, local to each machine, never hashed, and safe to delete",
            "Humans read them but don't edit them",
        ],
    );
}

#[test]
fn guide_hashing_boundary_page() {
    let text = help("guide/hashing-boundary");
    let paragraph = text
        .lines()
        .find(|l| l.starts_with("> "))
        .expect("the boundary paragraph");
    assert!(
        text.lines().nth(2) == Some(paragraph),
        "the paragraph isn't first"
    );
    assert!(
        help("contract").lines().any(|l| l == paragraph),
        "oughta help contract has another paragraph"
    );
    assert_has(
        "guide/hashing-boundary",
        &text,
        &[
            "## Inside the boundary",
            "## Outside the boundary",
            "| Libraries | ",
            "| Language versions | ",
            "| System tools, OS | ",
        ],
    );
}

#[test]
fn guide_meta_oughts_page() {
    let text = help("guide/meta-oughts");
    assert_has(
        "guide/meta-oughts",
        &text,
        &[
            "A meta-ought is an ought whose subject is other oughts. It's an ordinary ought",
            "```yaml\n# oughts/meta.yaml",
            "`oughta status --format json` and `oughta history --format json`",
            "ctx.create_ctx_for_rig(\"NAME\")",
            "subject_root = PATH",
            "never the working tree",
        ],
    );
}
