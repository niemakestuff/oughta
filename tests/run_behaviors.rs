//! The run area: oughta's own errors, flags, the human and JSON output of `run`, `drill` and
//! `status`, commands and readings. Each test backs the ought of the same name.

mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{PASSING_RIG, lock, names, oughta, sleep_cmd, write};
use serde_json::Value;

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// `oughta ARGS`: exit code, stdout and stderr.
fn go(p: &Path, args: &[&str]) -> Out {
    let out = oughta(p).args(args).output().unwrap();
    Out {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `oughta ARGS --format json`: exit code and the document.
fn json(p: &Path, args: &[&str]) -> (i32, Value) {
    let out = oughta(p)
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let v = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (out.status.code().unwrap_or(-1), v)
}

/// The row or entry named `name` of a run, drill or status document.
fn row<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no {name}: {v}"))
}

fn keys(v: &Value) -> Vec<String> {
    v.as_object().unwrap().keys().cloned().collect()
}

/// The line showing `name` with `symbol` and `label`, and the lines after it.
fn line_of<'a>(out: &'a str, symbol: &str, label: &str, name: &str) -> (&'a str, Vec<&'a str>) {
    let head = format!("{symbol} {label:<8} {name}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == head || l.starts_with(&format!("{head} ")))
        .unwrap_or_else(|| panic!("no line {head:?}: {out}"));
    (lines[at], lines[at + 1..].to_vec())
}

/// A rig for `when: always` whose probe has `body`.
fn rig(body: &str) -> String {
    format!(
        "def probe(ctx: Context) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A rig whose cue fires only when `OUGHTA_FIRE` is `yes`, and whose probe has `body`.
fn cue_rig(body: &str) -> String {
    format!(
        "def cue(ctx: Context, OUGHTA_FIRE: str = \"\") -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: Context) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    )
}

/// A rig with a drill probe whose cases pass while `flag.txt` exists in the project root.
const DRILL_RIG: &str = "def judge(n: int) -> Verdict:\n    if n < 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is too big\" % n)\n\ndef probe(ctx: Context) -> Verdict:\n    return judge(1)\n\ndef case(ctx: Context, param: int) -> Verdict:\n    if not ctx.read_file(\"flag.txt\").is_ok:\n        return judge(param + 100)\n    return judge(param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (50, Verdict.Fail)])\n";

/// A rig whose drill case fails with an error.
const DRILL_ERROR_RIG: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    fail(\"case broke\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";

fn fail_rig(reason: &str) -> String {
    rig(&format!("    return Verdict.Fail(\"{reason}\")"))
}

/// A spec file `oughts/t.yaml` with concrete oughts `(name, when)`, plus `extra` lines.
fn spec(oughts: &[(&str, &str)], extra: &str) -> String {
    let mut s = String::from("intent: t\n");
    for (name, when) in oughts {
        s.push_str(&format!("{name}:\n  intent: {name}.\n  when: {when}\n"));
    }
    s + extra
}

/// A fresh project with `spec` and the given rigs, nothing locked.
fn project(spec: &str, rigs: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    write(dir.path(), "oughts/t.yaml", spec);
    for (name, text) in rigs {
        write(dir.path(), &format!(".oughta/rigs/{name}/rig.star"), text);
    }
    dir
}

fn locked(p: &Path, targets: &[&str]) {
    let (code, out) = lock(p, targets);
    assert_eq!(code, 0, "{out}");
}

/// Appends a comment to a rig, making a locked ought MODIFIED.
fn touch_rig(p: &Path, name: &str) {
    let path = p.join(format!(".oughta/rigs/{name}/rig.star"));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text + "# touched\n").unwrap();
}

/// The project root as oughta names it: canonical, without Windows' `\\?\`.
fn canonical(p: &Path) -> PathBuf {
    let c = std::fs::canonicalize(p).unwrap();
    let s = c.to_string_lossy();
    PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
}

// ---------------------------------------------------------------- errors

#[test]
fn no_project_error_wording() {
    let empty = tempfile::tempdir().unwrap();
    for command in ["run", "drill", "status", "lock", "history"] {
        let o = go(empty.path(), &[command]);
        assert_eq!(o.code, 2, "{command}");
        assert_eq!(
            o.stderr,
            "E0101: no oughta project here: no `.oughta/` in this directory or any parent. Run `oughta init` to create one\n",
            "{command}"
        );
    }
}

#[test]
fn unknown_target_error_wording() {
    // A locked, passing ought next to the typo, and a WIP one: every command that takes targets
    // refuses the whole command, so nothing runs and nothing is written.
    let dir = project(
        &spec(
            &[("x", "always")],
            "w:\n  intent: w.\n  when: always\n  wip: true\n",
        ),
        &[("x", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    let lock_before = common::read(p, ".oughta/oughta.lock");
    for command in ["run", "drill", "status", "lock", "history"] {
        for targets in [&["nope"][..], &["x", "nope"]] {
            let o = go(p, &[&[command][..], targets].concat());
            assert_eq!(o.code, 2, "{command} {targets:?}");
            assert_eq!(
                o.stderr,
                "E0102: `nope` is not an ought in the spec. Run `oughta status` to list the oughts\n",
                "{command} {targets:?}"
            );
            assert_eq!(o.stdout, "", "{command} {targets:?}");
        }
        let o = go(p, &[command, "w"]);
        assert_ne!(
            o.code, 2,
            "{command}: a WIP ought is a valid target: {}",
            o.stderr
        );
    }
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_before);
    let state = p.join(".oughta/rigs/x/state");
    let written = std::fs::read_dir(&state).map(|d| d.count()).unwrap_or(0);
    assert_eq!(written, 0, "a reading was written to {}", state.display());
}

#[test]
fn nested_run_error_wording() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    for args in [
        &["run"][..],
        &["drill"][..],
        &["lock"][..],
        &["init"][..],
        &["init", "--agents-md", "no", "--ci-setup", "none"][..],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", p)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!(
                "E0103: `oughta {}` refuses to run inside a rig of the same project (OUGHTA_IS_RUNNING names this project). Load the rig with `load(\"rig:NAME\", ...)` instead\n",
                args[0]
            )
        );
    }
}

#[test]
fn file_errors_name_the_file() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    let lock_file = p.join(".oughta/oughta.lock");
    let _ = std::fs::remove_file(&lock_file);
    std::fs::create_dir(&lock_file).unwrap();
    for command in ["status", "run", "lock"] {
        let o = go(p, &[command]);
        assert_eq!(o.code, 2, "{command}: {}", o.stderr);
        let message = o.stderr.trim_end();
        let (path, reason) = message
            .strip_prefix("E0104: ")
            .and_then(|m| m.split_once("oughta.lock: "))
            .unwrap_or_else(|| panic!("{command}: {message}"));
        assert!(path.contains(".oughta"), "{message}");
        assert!(!reason.trim().is_empty(), "the system's reason: {message}");
    }
    // A spec file that can't be read: a link named like one, whose target is gone.
    let dir = common::project();
    let p = dir.path();
    std::fs::create_dir_all(p.join("oughts")).unwrap();
    let (link, gone) = (p.join("oughts").join("a.yaml"), p.join("gone"));
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&gone)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&gone, &link).is_ok();
    assert!(made, "can't make a link");
    let o = go(p, &["status"]);
    assert_eq!(o.code, 2, "{}", o.stderr);
    let message = o.stderr.trim_end();
    let (path, reason) = message
        .strip_prefix("E0104: ")
        .and_then(|m| m.rsplit_once(": "))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(
        path.replace('\\', "/").ends_with("/oughts/a.yaml"),
        "{message}"
    );
    assert!(
        reason.contains("os error"),
        "the system's message: {message}"
    );
}

#[test]
fn unknown_help_topic_wording() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [
        "nope",
        "e9999",
        "E9999",
        "guide",
        "guide/nope",
        "agents.md",
        "é123",
        "E012é",
    ] {
        let o = go(dir.path(), &["help", topic]);
        assert_eq!(o.code, 2, "oughta help {topic}");
        assert_eq!(o.stdout, "", "oughta help {topic}");
        assert_eq!(
            o.stderr,
            format!("E0105: unknown help topic `{topic}`. Run `oughta help` to list the topics\n")
        );
    }
}

#[test]
fn unrunnable_drift_error_wording() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        for (given, shown) in [
            ("MISSING,WIP", "WIP"),
            ("MISSING,broken", "BROKEN"),
            ("MISSING,Orphan", "ORPHAN"),
            ("BROKEN", "BROKEN"),
            ("wip", "WIP"),
            ("OK", "OK"),
            ("missing,ok", "OK"),
        ] {
            let o = go(p, &[command, "--drift", given]);
            assert_eq!(o.code, 2, "{command} {given}");
            assert_eq!(o.stdout, "", "nothing runs: {command} {given}");
            let why = if shown == "OK" {
                "OK oughts are always read"
            } else {
                "there's nothing valid to run"
            };
            assert_eq!(
                o.stderr,
                format!(
                    "E0106: --drift {shown} is not allowed here: {why}. Allowed: MISSING, STALE, MODIFIED\n"
                )
            );
        }
    }
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing was read"
    );
}

#[test]
fn interrupt_message() {
    let dir = project(
        &spec(&[("x", "always")], ""),
        &[(
            "x",
            &rig(&format!(
                "    ctx.run_command({})\n    return Verdict.Pass",
                sleep_cmd(30)
            )),
        )],
    );
    let p = dir.path();
    locked(p, &[]);
    let mut command = std::process::Command::new(common::bin());
    command
        .args(["run", "--format", "json"])
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP);
        common::ensure_console();
    }
    #[cfg_attr(unix, allow(unused_mut))]
    let mut child = command.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
        if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } == 0 {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "could not send Ctrl-Break: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    #[cfg(unix)]
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(130));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "E0703: interrupted; nothing from this run was written\n"
    );
    assert!(out.stdout.is_empty(), "no JSON on an interrupt");
}

// ---------------------------------------------------------------- flags

#[test]
fn drift_lists_comma_separated_any_case() {
    let dir = project(
        &spec(&[("x", "always"), ("y", "always")], ""),
        &[("x", PASSING_RIG), ("y", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["x"]);
    let concrete = |v: &Value| -> Vec<String> {
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "concrete")
            .map(|e| e["name"].as_str().unwrap().to_string())
            .collect()
    };
    let (code, v) = json(p, &["status", "--drift", "missing,Ok"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(concrete(&v), ["x", "y"]);
    let (_, v) = json(p, &["status", "--drift", "Missing"]);
    assert_eq!(concrete(&v), ["y"]);
    let (_, v) = json(p, &["run", "--skip-cue", "--drift", "stale,missing"]);
    assert_eq!(row(&v, "y")["result"], "read", "{v}");
    let (_, v) = json(p, &["drill", "--drift", "Stale,MISSING"]);
    assert_eq!(row(&v, "y")["result"], "read", "{v}");
    for args in [
        &["status", "--drift", "nope"][..],
        &["run", "--drift", "MISSING,nope"][..],
        &["drill", "--drift", "sometimes"][..],
    ] {
        assert_eq!(go(p, args).code, 2, "{args:?}");
    }
}

#[test]
fn format_is_human_or_json() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill", "status", "history"] {
        let o = go(p, &[command]);
        assert!(
            !o.stdout.starts_with('{') && !o.stdout.is_empty(),
            "{command} is human by default: {}",
            o.stdout
        );
        let (_, v) = json(p, &[command]);
        assert!(v.is_object(), "{command}");
        for format in ["xml", "JSON", "Human"] {
            assert_eq!(
                go(p, &[command, "--format", format]).code,
                2,
                "{command} --format {format}"
            );
        }
    }
}

#[test]
fn command_one_line_descriptions() {
    let dir = tempfile::tempdir().unwrap();
    let o = go(dir.path(), &["--help"]);
    assert_eq!(o.code, 0);
    let expected = [
        (
            "init",
            "Set up or update the project: a short questionnaire. Safe to re-run; only asks about what's missing or out of date",
        ),
        ("run", "Run cues; take readings for oughts whose cue fires"),
        (
            "drill",
            "Run each rig's drill probe against mock data instead of the real subject",
        ),
        (
            "status",
            "The ought tree: drift and last verdict of each concrete ought, and the derived verdict of each abstract one; runs nothing",
        ),
        (
            "lock",
            "Make the lock match the spec and rigs, after running each rig's drill cases",
        ),
        ("history", "Past readings"),
        (
            "help",
            "Everything the tool explains about itself: commands, topics and error codes",
        ),
    ];
    for (command, description) in expected {
        assert!(
            o.stdout.lines().any(|l| {
                let l = l.trim();
                l.strip_prefix(command)
                    .is_some_and(|rest| rest.starts_with(' ') && rest.trim() == description)
            }),
            "{command}: {}",
            o.stdout
        );
    }
}

// ---------------------------------------------------------------- human output

#[test]
fn labels_have_fixed_symbols() {
    let dir = project(
        &spec(
            &[
                ("p", "always"),
                ("f", "always"),
                ("u", "always"),
                ("e", "always"),
                ("n", "when asked"),
                ("w", "always"),
            ],
            "",
        ),
        &[
            ("p", PASSING_RIG),
            ("f", &fail_rig("bad")),
            ("u", &rig("    return Verdict.Unknown(\"offline\")")),
            ("e", &rig("    fail(\"boom\")")),
            ("n", &cue_rig("    return Verdict.Pass")),
            ("w", PASSING_RIG),
            ("m", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    write(
        p,
        "oughts/t.yaml",
        &spec(
            &[
                ("p", "always"),
                ("f", "always"),
                ("u", "always"),
                ("e", "always"),
                ("n", "when asked"),
                ("w", "always"),
                ("m", "always"),
            ],
            "",
        )
        .replace("w.\n  when: always\n", "w.\n  when: always\n  wip: true\n"),
    );
    let o = go(p, &["run"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    for (symbol, label, name) in [
        ("✓", "PASS", "p"),
        ("✗", "FAIL", "f"),
        ("?", "UNKNOWN", "u"),
        ("✗", "ERROR", "e"),
        ("?", "NOT READ", "n"),
        ("-", "WIP", "w"),
        ("!", "MISSING", "m"),
    ] {
        line_of(&o.stdout, symbol, label, name);
    }
    // Drill results.
    let dir = project(
        &spec(&[("dp", "always"), ("df", "always")], ""),
        &[("dp", DRILL_RIG), ("df", DRILL_RIG)],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    locked(p, &["dp"]);
    let o = go(p, &["drill", "--drift", "MISSING"]);
    line_of(&o.stdout, "✓", "DRILL PASS", "dp");
    std::fs::remove_file(p.join("flag.txt")).unwrap();
    let o = go(p, &["drill", "--drift", "MISSING"]);
    line_of(&o.stdout, "✗", "DRILL FAIL", "df");
}

#[test]
fn colors_only_for_terminals() {
    let dir = project(
        &spec(
            &[
                ("p", "always"),
                ("f", "always"),
                ("u", "always"),
                ("e", "always"),
                ("w", "always"),
                ("m", "always"),
            ],
            "",
        ),
        &[
            ("p", PASSING_RIG),
            ("f", &fail_rig("bad")),
            ("u", &rig("    return Verdict.Unknown(\"offline\")")),
            ("e", &rig("    fail(\"boom\")")),
            ("w", PASSING_RIG),
            ("m", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["p", "f", "u", "e", "w"]);
    let text = std::fs::read_to_string(p.join("oughts/t.yaml")).unwrap();
    write(
        p,
        "oughts/t.yaml",
        &text.replace("w.\n  when: always\n", "w.\n  when: always\n  wip: true\n"),
    );
    // Standard output is a pipe here, so only the variables can turn colors on.
    let run = |env: &[(&str, &str)]| {
        let mut cmd = oughta(p);
        cmd.arg("run")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env_remove("TERM");
        for (key, value) in env {
            cmd.env(key, value);
        }
        String::from_utf8_lossy(&cmd.output().unwrap().stdout).into_owned()
    };
    let colored = run(&[("CLICOLOR_FORCE", "1")]);
    for (style, label, name) in [
        ("[32m", "✓ PASS    ", "p"),
        ("[31m", "✗ FAIL    ", "f"),
        ("[31m", "✗ ERROR   ", "e"),
        ("[33m", "? UNKNOWN ", "u"),
        ("[33m", "! MISSING ", "m"),
        ("[2m", "- WIP     ", "w"),
    ] {
        let head = format!("{style}{label} {name}");
        assert!(
            colored.lines().any(|l| l.starts_with(&head)),
            "{head:?} in {colored:?}"
        );
    }
    // CLICOLOR_FORCE wins over CLICOLOR=0 and a TERM without colors, and an empty NO_COLOR
    // counts as unset.
    for env in [
        &[("CLICOLOR_FORCE", "1"), ("CLICOLOR", "0")][..],
        &[("CLICOLOR_FORCE", "1"), ("TERM", "dumb")],
        &[("CLICOLOR_FORCE", "1"), ("NO_COLOR", "")],
    ] {
        let out = run(env);
        assert!(out.contains("[32m✓ PASS"), "{env:?}: {out:?}");
    }
    // Piped, with NO_COLOR even when forced, with an empty CLICOLOR_FORCE, or with CLICOLOR=1,
    // which asks for colors only on a terminal: no escape codes.
    for env in [
        &[][..],
        &[("NO_COLOR", "1")],
        &[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")],
        &[("CLICOLOR_FORCE", "")],
        &[("CLICOLOR", "1")],
        &[("CLICOLOR", "1"), ("TERM", "xterm-256color")],
    ] {
        let plain = run(env);
        assert!(
            !plain.contains('') && plain.contains("✓ PASS"),
            "{env:?}: {plain:?}"
        );
    }
}

#[test]
fn text_under_a_line_is_not_colored() {
    // A reason and print() output holding an unclosed color, a screen clear, a cursor move, a
    // carriage return and a bell, shown where colors go through (CLICOLOR_FORCE, as on a
    // terminal): only the line's own color is left, and JSON keeps the text as it was.
    let text = "\\x1b[31mred\\x1b[2J\\x1b[Hcleared\\rback\\x07bell\\ttab";
    let dir = project(
        &spec(&[("x", "always")], ""),
        &[(
            "x",
            &rig(&format!(
                "    print(\"{text}\\x1b[0\")\n    return Verdict.Fail(\"{text}\")"
            )),
        )],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill", "history"] {
        let out = oughta(p)
            .arg(command)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env("CLICOLOR_FORCE", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let lines: Vec<&str> = stdout.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.starts_with("\x1b[31m✗ FAIL     x"))
            .unwrap_or_else(|| panic!("{command}: no colored FAIL line: {stdout:?}"));
        assert!(lines[at].ends_with("\x1b[0m"), "{command}: {stdout:?}");
        let want: &[&str] = if command == "history" {
            &["           redclearedbackbell\ttab"]
        } else {
            &[
                "           redclearedbackbell\ttab",
                "           output:",
                "             redclearedbackbell\ttab",
            ]
        };
        assert_eq!(
            &lines[at + 1..at + 1 + want.len()],
            want,
            "{command}: {stdout:?}"
        );
        // Every other line is a reading's own colored line or has no escape codes.
        for line in lines {
            let own = line.starts_with("\x1b[31m✗ FAIL     x")
                && line.ends_with("\x1b[0m")
                && line.matches('\x1b').count() == 2;
            assert!(
                own || !line.contains(['\x1b', '\r', '\x07']),
                "{command}: {line:?} in {stdout:?}"
            );
        }
    }
    let (_, v) = json(p, &["run"]);
    assert_eq!(
        row(&v, "x")["reason"],
        "\x1b[31mred\x1b[2J\x1b[Hcleared\rback\x07bell\ttab"
    );
}

#[test]
fn error_reasons_in_parentheses() {
    let dir = project(
        &spec(&[("one", "always"), ("two", "always")], ""),
        &[
            ("one", &rig("    fail(\"boom\")")),
            ("two", &rig("    fail(\"first\\nsecond\")")),
            ("dr", DRILL_ERROR_RIG),
            (
                "dr2",
                &DRILL_ERROR_RIG.replace("case broke", "case\\nbroke"),
            ),
        ],
    );
    let p = dir.path();
    locked(p, &["one", "two"]);
    let o = go(p, &["run"]);
    let (_, after) = line_of(&o.stdout, "✗", "ERROR", "one");
    assert_eq!(
        after[0],
        "           (.oughta/rigs/one/rig.star:2: fail: boom)"
    );
    let (_, after) = line_of(&o.stdout, "✗", "ERROR", "two");
    assert_eq!(
        after[0],
        "           .oughta/rigs/two/rig.star:2: fail: first"
    );
    assert_eq!(after[1], "             second");
    // A drill probe's error.
    write(
        p,
        "oughts/t.yaml",
        &spec(
            &[
                ("one", "always"),
                ("two", "always"),
                ("dr", "always"),
                ("dr2", "always"),
            ],
            "",
        ),
    );
    let o = go(p, &["drill", "dr", "dr2", "--drift", "MISSING"]);
    let (_, after) = line_of(&o.stdout, "✗", "ERROR", "dr");
    assert!(
        after[0].starts_with("           (") && after[0].ends_with("case broke)"),
        "{}",
        o.stdout
    );
    let (_, after) = line_of(&o.stdout, "✗", "ERROR", "dr2");
    assert!(
        after[0].starts_with("           .oughta/rigs/dr2/") && after[0].ends_with("case"),
        "{}",
        o.stdout
    );
    assert_eq!(after[1], "             broke", "{}", o.stdout);
    // A cue-skipped ought's last ERROR shows its reason the same way.
    let dir = project(
        &spec(&[("x", "when asked")], ""),
        &[("x", &cue_rig("    fail(\"boom\")"))],
    );
    let p = dir.path();
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 1);
    let o = go(p, &["run"]);
    let (line, after) = line_of(&o.stdout, "✗", "ERROR", "x");
    assert!(line.ends_with(" ago · cue skipped"), "{}", o.stdout);
    assert_eq!(
        after[0], "           (.oughta/rigs/x/rig.star:5: fail: boom)",
        "{}",
        o.stdout
    );
}

#[test]
fn printed_output_block() {
    let dir = project(
        &spec(&[("x", "always"), ("y", "always"), ("z", "always")], ""),
        &[
            (
                "x",
                &rig("    print(\"a\\n  b\\n\\n\")\n    return Verdict.Fail(\"bad\")"),
            ),
            (
                "y",
                &rig("    print(\"  \\n\")\n    return Verdict.Fail(\"bad\")"),
            ),
            ("z", &rig("    print(\"fine\")\n    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        let o = go(p, &[command]);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "x");
        assert_eq!(
            after[..4],
            [
                "           bad",
                "           output:",
                "             a",
                "               b"
            ],
            "{command}: {}",
            o.stdout
        );
        assert!(after[4].starts_with("✗ FAIL     y"), "{}", o.stdout);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "y");
        assert_eq!(after[0], "           bad", "{}", o.stdout);
        assert!(after[1].starts_with("✓ PASS"), "blank output isn't shown");
        // A passing ought's output only with -v.
        assert!(!o.stdout.contains("fine"), "{}", o.stdout);
        let o = go(p, &[command, "z", "-v"]);
        let (_, after) = line_of(&o.stdout, "✓", "PASS", "z");
        assert_eq!(after[..2], ["           output:", "             fine"]);
    }
}

#[test]
fn output_shown_without_v_only_for_failures() {
    let drill = |verdict: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    print(\"said by the drill\")\n    {verdict}\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    let dir = project(
        &spec(
            &[
                ("p", "always"),
                ("f", "always"),
                ("u", "always"),
                ("e", "always"),
                ("dp", "always"),
                ("df", "always"),
                ("de", "always"),
            ],
            "",
        ),
        &[
            (
                "p",
                &rig("    print(\"said by p\")\n    return Verdict.Pass"),
            ),
            (
                "f",
                &rig("    print(\"said by f\")\n    return Verdict.Fail(\"bad\")"),
            ),
            (
                "u",
                &rig("    print(\"said by u\")\n    return Verdict.Unknown(\"unsure\")"),
            ),
            ("e", &rig("    print(\"said by e\")\n    fail(\"boom\")")),
            (
                "dp",
                &drill("return Verdict.Pass if param == 1 else Verdict.Fail(\"no\")"),
            ),
            ("df", &drill("return Verdict.Pass")),
            ("de", &drill("fail(\"broke\")")),
        ],
    );
    let p = dir.path();
    let o = go(p, &["run", "p", "f", "u", "e", "--drift", "MISSING"]);
    assert!(
        o.stdout.contains("said by f") && o.stdout.contains("said by e"),
        "{}",
        o.stdout
    );
    assert!(
        !o.stdout.contains("said by p") && !o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    let o = go(p, &["drill", "--drift", "MISSING"]);
    assert!(
        o.stdout.contains("said by f") && o.stdout.contains("said by e"),
        "{}",
        o.stdout
    );
    assert!(
        !o.stdout.contains("said by p") && !o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    // The lines under the line starting with `head`, up to the next ought's line.
    let under = |out: &str, head: &str| -> String {
        out.lines()
            .skip_while(|l| !l.starts_with(head))
            .skip(1)
            .take_while(|l| l.starts_with(' '))
            .collect::<Vec<_>>()
            .join("\n")
    };
    for head in ["✗ DRILL FAIL df", "✗ ERROR      de"] {
        assert!(
            under(&o.stdout, head).contains("said by the drill"),
            "{head}: {}",
            o.stdout
        );
    }
    assert!(
        o.stdout.contains("✓ DRILL PASS dp") && under(&o.stdout, "✓ DRILL PASS dp").is_empty(),
        "{}",
        o.stdout
    );
    // With -v, every one shows its output.
    let o = go(p, &["run", "p", "u", "--drift", "MISSING", "-v"]);
    assert!(
        o.stdout.contains("said by p") && o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    let o = go(p, &["drill", "dp", "--drift", "MISSING", "-v"]);
    assert!(o.stdout.contains("said by the drill"), "{}", o.stdout);
}

#[test]
fn fail_and_unknown_reasons_shown_as_given() {
    let dir = project(
        &spec(&[("f", "always"), ("u", "always")], ""),
        &[
            ("f", &fail_rig("the (first) thing is off")),
            ("u", &rig("    return Verdict.Unknown(\"can't tell\")")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    for args in [&["run"][..], &["run", "-v"], &["drill"], &["drill", "-v"]] {
        let o = go(p, args);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "f");
        assert_eq!(
            after[0], "           the (first) thing is off",
            "{args:?}: {}",
            o.stdout
        );
        let (_, after) = line_of(&o.stdout, "?", "UNKNOWN", "u");
        assert_eq!(after[0], "           can't tell", "{args:?}: {}", o.stdout);
    }
}

#[test]
fn drifted_reading_says_its_drift() {
    let dir = project(
        &spec(&[("x", "always"), ("d", "always")], ""),
        &[("x", PASSING_RIG), ("d", DRILL_RIG)],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    locked(p, &[]);
    touch_rig(p, "x");
    touch_rig(p, "d");
    let o = go(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "PASS", "x");
    let detail = line.trim_start_matches("✓ PASS     x").trim();
    let (time, drift) = detail.split_once(" · ").unwrap();
    assert!(
        time.ends_with('s') && time[..time.len() - 1].parse::<f64>().is_ok(),
        "{line}"
    );
    assert_eq!(drift, "drift MODIFIED");
    let (_, v) = json(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(row(&v, "x")["verdict"], "PASS");
    assert_eq!(row(&v, "x")["passing"], false);
    let o = go(p, &["drill", "d", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "DRILL PASS", "d");
    assert_eq!(line, "✓ DRILL PASS d  drift MODIFIED");
}

#[test]
fn skipped_failure_shows_its_reason() {
    let dir = project(
        &spec(&[("x", "when asked")], ""),
        &[("x", &cue_rig("    return Verdict.Fail(\"bad\")"))],
    );
    let p = dir.path();
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 1);
    let o = go(p, &["run"]);
    assert_eq!(o.code, 1);
    let (line, after) = line_of(&o.stdout, "✗", "FAIL", "x");
    assert!(
        line.starts_with("✗ FAIL     x  last reading ") && line.ends_with(" ago · cue skipped"),
        "{line}"
    );
    assert_eq!(after[0], "           bad");
    let o = go(p, &["run", "-v"]);
    let (line, _) = line_of(&o.stdout, "✗", "FAIL", "x");
    let cue = line.rsplit_once(" · cue skipped · cue ").unwrap().1;
    assert!(
        cue.ends_with("ms") && cue[..cue.len() - 2].parse::<u64>().is_ok(),
        "{line}"
    );
}

#[test]
fn skipped_drifted_verdict_says_its_drift() {
    let dir = project(
        &spec(&[("x", "when asked")], ""),
        &[("x", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    touch_rig(p, "x");
    assert_eq!(
        go(p, &["run", "x", "--skip-cue", "--drift", "MODIFIED"]).code,
        1
    );
    // The cue says not now: the last PASS shows, but it doesn't count while x is drifted.
    let o = go(p, &["run", "x", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    let (line, _) = line_of(&o.stdout, "✓", "PASS", "x");
    assert!(
        line.starts_with("✓ PASS     x  last reading ")
            && line.ends_with(" ago · cue skipped · drift MODIFIED"),
        "{line}"
    );
}

#[test]
fn not_read_hint_includes_drift() {
    let dir = project(
        &spec(&[("x", "when asked"), ("y", "when asked")], ""),
        &[
            ("x", &cue_rig("    return Verdict.Pass")),
            ("y", &cue_rig("    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    touch_rig(p, "x");
    let o = go(p, &["run", "--drift", "MODIFIED"]);
    assert_eq!(o.code, 1);
    let (line, after) = line_of(&o.stdout, "?", "NOT READ", "x");
    assert!(line.ends_with("  cue skipped"), "{line}");
    assert_eq!(
        after[0],
        "           no reading under the current rig: oughta run x --skip-cue --drift MODIFIED"
    );
    let (_, after) = line_of(&o.stdout, "?", "NOT READ", "y");
    assert_eq!(
        after[0],
        "           no reading under the current rig: oughta run y --skip-cue"
    );
}

#[test]
fn drill_anyway_hint() {
    let dir = project(
        &spec(&[("s", "always"), ("m", "always"), ("o", "always")], ""),
        &[("s", PASSING_RIG), ("m", PASSING_RIG), ("o", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["s", "o"]);
    let text = std::fs::read_to_string(p.join("oughts/t.yaml")).unwrap();
    write(p, "oughts/t.yaml", &text.replace("s.\n", "s, changed.\n"));
    touch_rig(p, "o");
    let o = go(p, &["drill"]);
    assert_eq!(o.code, 1);
    for (name, drift) in [("s", "STALE"), ("m", "MISSING"), ("o", "MODIFIED")] {
        let (_, after) = line_of(&o.stdout, "!", drift, name);
        assert_eq!(
            after[1],
            format!("           To drill it anyway: oughta drill {name} --drift {drift}"),
            "{}",
            o.stdout
        );
    }
    assert!(!o.stdout.contains("--skip-cue"), "{}", o.stdout);
}

#[test]
fn no_anyway_hint_for_broken() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    write(p, ".oughta/rigs/x/rig.star", "def main(\n");
    for command in ["run", "drill"] {
        let o = go(p, &[command]);
        assert_eq!(o.code, 1);
        let (_, after) = line_of(&o.stdout, "!", "BROKEN", "x");
        assert!(
            after[0].starts_with("           E0205: x is BROKEN: ")
                && after[0].ends_with("Fix .oughta/rigs/x/, then run: oughta lock x"),
            "{}",
            o.stdout
        );
        assert!(!o.stdout.contains("anyway"), "{command}: {}", o.stdout);
    }
}

#[test]
fn missing_without_rig_says_build_it() {
    let dir = project(&spec(&[("x", "always")], ""), &[]);
    let p = dir.path();
    for args in [
        &["run", "--drift", "MISSING", "--skip-cue"][..],
        &["drill", "--drift", "MISSING"][..],
    ] {
        let o = go(p, args);
        assert_eq!(o.code, 1, "{args:?}");
        let (line, after) = line_of(&o.stdout, "!", "MISSING", "x");
        assert_eq!(line, "! MISSING  x  not locked yet");
        assert_eq!(
            after[0],
            "           E0201: x is MISSING: it has no rig yet. Build .oughta/rigs/x/rig.star, then run: oughta lock x"
        );
        assert!(!o.stdout.contains("anyway"), "{}", o.stdout);
        let (_, v) = json(p, args);
        assert_eq!(row(&v, "x")["result"], "not_run");
    }
    assert!(!p.join(".oughta/rigs/x").exists(), "nothing read");
}

#[test]
fn run_leaves_out_unlocked_wip() {
    let dir = project(
        "intent: t\ng:\n  intent: G.\n  a:\n    intent: A.\n    when: always\n  w:\n    intent: W.\n    when: always\n    wip: true\n",
        &[("a", PASSING_RIG), ("w", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        assert_eq!(names(&json(p, &[command]).1), ["a"], "{command}");
        assert_eq!(names(&json(p, &[command, "g"]).1), ["a"], "{command} g");
        let (_, v) = json(p, &[command, "w"]);
        assert_eq!(names(&v), ["w"], "{command} w");
        assert_eq!(row(&v, "w")["drift"], "WIP");
    }
}

#[test]
fn nothing_checked_summary() {
    let dir = common::project();
    for command in ["run", "drill"] {
        let o = go(dir.path(), &[command]);
        assert_eq!((o.code, o.stdout.as_str()), (0, "nothing checked\n"));
    }
    let dir = project(
        "intent: t\ng:\n  intent: G.\n  w:\n    intent: W.\n    when: always\n    wip: true\n",
        &[],
    );
    for command in ["run", "drill"] {
        let o = go(dir.path(), &[command, "g"]);
        assert_eq!(
            (o.code, o.stdout.as_str()),
            (1, "nothing checked: all targets are WIP\n"),
            "{command}"
        );
        let o = go(dir.path(), &[command, "w"]);
        assert_eq!(o.code, 1);
        assert!(
            o.stdout
                .ends_with("- WIP      w\n\nnothing checked: all targets are WIP\n"),
            "{}",
            o.stdout
        );
    }
}

#[test]
fn summary_counts_in_order_of_appearance() {
    let all = [
        ("f", "always"),
        ("p", "always"),
        ("u", "always"),
        ("e", "always"),
        ("p2", "always"),
        ("n", "when asked"),
        ("m", "always"),
        ("w", "always"),
        ("s", "always"),
    ];
    let dir = project(
        &spec(&all, ""),
        &[
            ("f", &fail_rig("bad")),
            ("p", PASSING_RIG),
            ("u", &rig("    return Verdict.Unknown(\"offline\")")),
            ("e", &rig("    fail(\"boom\")")),
            ("p2", PASSING_RIG),
            ("n", &cue_rig("    return Verdict.Pass")),
            ("m", PASSING_RIG),
            ("w", PASSING_RIG),
            ("s", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["f", "p", "u", "e", "p2", "n", "w", "s"]);
    let text = std::fs::read_to_string(p.join("oughts/t.yaml")).unwrap();
    write(
        p,
        "oughts/t.yaml",
        &text
            .replace("w.\n  when: always\n", "w.\n  when: always\n  wip: true\n")
            .replace("s.\n", "s, changed.\n"),
    );
    let o = go(p, &["run"]);
    let lines: Vec<&str> = o.stdout.lines().collect();
    let summary = lines[lines.len() - 1];
    assert_eq!(lines[lines.len() - 2], "", "{}", o.stdout);
    let (counts, total) = summary.split_once(" · ").unwrap();
    assert_eq!(
        counts,
        "1 failed, 2 passed, 1 unknown, 1 errors, 1 not read, 1 missing, 1 still locked WIP, 1 stale"
    );
    let total = total.strip_suffix("s total").unwrap();
    assert!(
        total.parse::<f64>().is_ok() && total.split_once('.').unwrap().1.len() == 1,
        "{summary}"
    );
    // Drill results.
    let dir = project(
        &spec(&[("dp", "always"), ("df", "always")], ""),
        &[("dp", DRILL_RIG), ("df", DRILL_RIG)],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    locked(p, &[]);
    // `df` now fails its cases: `dp` reads the flag, `df` a copy that's gone.
    write(
        p,
        ".oughta/rigs/df/rig.star",
        &DRILL_RIG.replace("flag.txt", "other.txt"),
    );
    let o = go(p, &["drill"]);
    let summary = o.stdout.lines().last().unwrap();
    assert!(
        summary.starts_with("1 drill passed, 1 modified · "),
        "{}",
        o.stdout
    );
    let o = go(p, &["drill", "--drift", "MODIFIED"]);
    let summary = o.stdout.lines().last().unwrap();
    assert!(
        summary.starts_with("1 drill passed, 1 modified · "),
        "{}",
        o.stdout
    );
    std::fs::remove_file(p.join("flag.txt")).unwrap();
    let o = go(p, &["drill", "dp"]);
    let summary = o.stdout.lines().last().unwrap();
    assert!(summary.starts_with("1 drill failed · "), "{}", o.stdout);
}

// ---------------------------------------------------------------- JSON output

#[test]
fn run_json_top_level() {
    let dir = project(
        &spec(&[("y", "always"), ("x", "always")], ""),
        &[("y", &fail_rig("bad")), ("x", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        let out = oughta(p)
            .args([command, "--format", "json"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.starts_with("{\n  \"oughts\": [\n"), "indented: {text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(keys(&v), ["oughts", "summary", "exit_code"]);
        assert_eq!(names(&v), ["y", "x"]);
        assert_eq!(v["exit_code"], out.status.code().unwrap());
        assert_eq!(v["exit_code"], 1);
        let summary = v["summary"].as_str().unwrap();
        assert!(
            summary.starts_with("1 failed, 1 passed · ") && summary.ends_with("s total"),
            "{summary}"
        );
    }
    let (code, v) = json(p, &["run", "x"]);
    assert_eq!((code, v["exit_code"].as_i64()), (0, Some(0)));
}

#[test]
fn run_json_row_common_fields() {
    let dir = project(
        &spec(
            &[
                ("x", "always"),
                ("y", "always"),
                ("n", "when asked"),
                ("m", "always"),
            ],
            "",
        ),
        &[
            ("x", PASSING_RIG),
            ("y", &fail_rig("bad")),
            ("n", &cue_rig("    return Verdict.Pass")),
            ("m", PASSING_RIG),
            ("d", DRILL_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "y", "n"]);
    let (_, v) = json(p, &["run"]);
    let common = ["name", "drift", "passing", "result"];
    let expect = [
        ("x", true, "read"),
        ("y", false, "read"),
        ("n", false, "skipped"),
        ("m", false, "not_run"),
    ];
    for (name, passing, result) in expect {
        let r = row(&v, name);
        assert_eq!(keys(r)[..4], common, "{r}");
        assert_eq!(r["passing"], passing, "{r}");
        assert_eq!(r["result"], result, "{r}");
    }
    // Drilled rows.
    write(p, "flag.txt", "on\n");
    let (_, v) = json(p, &["drill", "x"]);
    assert_eq!(row(&v, "x")["result"], "read", "{v}");
    write(
        p,
        "oughts/t.yaml",
        &spec(&[("x", "always"), ("d", "always")], ""),
    );
    let (_, v) = json(p, &["drill", "d", "--drift", "MISSING"]);
    let r = row(&v, "d");
    assert_eq!(keys(r)[..4], common, "{r}");
    assert_eq!(
        (r["passing"].as_bool(), r["result"].as_str()),
        (Some(false), Some("drilled"))
    );
    // Busy rows: another run holds the ought.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.lock"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run", "x"]);
    let r = row(&v, "x");
    assert_eq!(keys(r)[..4], common, "{r}");
    assert_eq!(
        (r["passing"].as_bool(), r["result"].as_str()),
        (Some(true), Some("busy"))
    );
    held.unlock().unwrap();
}

#[test]
fn run_json_not_run_rows() {
    let dir = project(
        &spec(&[("m", "always"), ("l", "always")], ""),
        &[("m", PASSING_RIG), ("l", PASSING_RIG), ("w", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &["l"]);
    let wip = "w:\n  intent: W.\n  when: always\n  wip: true\n";
    write(
        p,
        "oughts/t.yaml",
        &spec(&[("m", "always"), ("l", "always")], wip)
            .replace("l.\n  when: always\n", "l.\n  when: always\n  wip: true\n"),
    );
    let (_, v) = json(p, &["run", "m", "l", "w"]);
    let m = row(&v, "m");
    assert_eq!(
        keys(m),
        ["name", "drift", "passing", "result", "code", "message"]
    );
    assert_eq!(m["code"], "E0201");
    assert_eq!(
        m["message"],
        "m is MISSING: its rig isn't locked yet. Check it with its drill cases, then run: oughta lock m"
    );
    let l = row(&v, "l");
    assert_eq!(
        (l["result"].as_str(), l["code"].as_str()),
        (Some("not_run"), Some("E0202"))
    );
    assert_eq!(
        l["message"],
        "l is WIP but still locked, so it counts as not passing. Run: oughta lock l"
    );
    // A WIP ought with no lock entry: nothing to explain.
    let w = row(&v, "w");
    assert_eq!(keys(w), ["name", "drift", "passing", "result"], "{w}");
    assert_eq!(w["result"], "not_run");
}

#[test]
fn run_json_read_rows() {
    let dir = project(
        &spec(&[("x", "always"), ("c", "when asked")], ""),
        &[
            (
                "x",
                &rig("    print(\"hi\\x7f\")\n    return Verdict.Fail(\"bad\\x7f\\x1b[31m\")"),
            ),
            ("c", &cue_rig("    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_FIRE", "yes")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let fields = [
        "name", "drift", "passing", "result", "verdict", "reason", "cue_ms", "probe_ms", "output",
    ];
    let x = row(&v, "x");
    assert_eq!(keys(x), fields);
    assert_eq!(x["verdict"], "FAIL");
    // As the probe gave them: control characters, DEL included, aren't dropped.
    assert_eq!(x["reason"], "bad\u{7f}\u{1b}[31m");
    assert!(x["cue_ms"].is_null(), "no cue: {x}");
    assert!(x["probe_ms"].is_u64(), "{x}");
    assert_eq!(x["output"], "hi\u{7f}\n");
    let c = row(&v, "c");
    assert_eq!(keys(c), fields);
    assert!(c["cue_ms"].is_u64(), "{c}");
    assert_eq!(
        (c["verdict"].as_str(), c["reason"].as_str()),
        (Some("PASS"), Some(""))
    );
}

#[test]
fn run_json_skipped_rows() {
    let dir = project(
        &spec(&[("n", "when asked")], ""),
        &[("n", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    let fields = [
        "name", "drift", "passing", "result", "verdict", "read_at", "cue_ms",
    ];
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(n["result"], "skipped");
    assert!(n["verdict"].is_null() && n["read_at"].is_null(), "{n}");
    assert!(n["cue_ms"].is_u64(), "{n}");
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 0);
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(n["verdict"], "PASS");
    let read_at = n["read_at"].as_str().unwrap();
    assert!(read_at.parse::<jiff::Timestamp>().is_ok(), "{read_at}");
    // Busy: the same fields, without a cue time.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/n/state/.lock"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(
        (n["result"].as_str(), n["verdict"].as_str()),
        (Some("busy"), Some("PASS"))
    );
    assert_eq!(n["read_at"], read_at);
    assert!(n["cue_ms"].is_null(), "{n}");
    held.unlock().unwrap();
}

#[test]
fn drill_json_rows() {
    let dir = project(
        &spec(&[("dp", "always"), ("df", "always"), ("de", "always")], ""),
        &[
            ("dp", DRILL_RIG),
            ("df", &DRILL_RIG.replace("flag.txt", "other.txt")),
            ("de", DRILL_ERROR_RIG),
        ],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    let (_, v) = json(p, &["drill", "--drift", "MISSING"]);
    let dp = row(&v, "dp");
    assert_eq!(
        keys(dp),
        [
            "name",
            "drift",
            "passing",
            "result",
            "output",
            "drill",
            "mismatches"
        ]
    );
    assert_eq!(dp["drill"], "DRILL PASS");
    assert_eq!(dp["mismatches"], serde_json::json!([]));
    let df = row(&v, "df");
    assert_eq!(df["drill"], "DRILL FAIL");
    assert_eq!(
        df["mismatches"],
        serde_json::json!([{ "case": 1, "expected": "PASS", "got": "FAIL", "reason": "101 is too big" }])
    );
    let de = row(&v, "de");
    assert_eq!(
        keys(de),
        [
            "name", "drift", "passing", "result", "output", "drill", "reason"
        ]
    );
    assert_eq!(de["drill"], "ERROR");
    assert!(
        de["reason"].as_str().unwrap().contains("case broke"),
        "{de}"
    );
}

// ---------------------------------------------------------------- commands and readings

#[test]
fn minimal_environment_is_exactly_these() {
    let dump = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let probe = format!(
        "def probe(ctx: Context, OUGHTA_DECLARED: str) -> Verdict:\n    return Verdict.Fail(ctx.run_command({dump}).value.standard_output)\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    );
    let dir = project(&spec(&[("x", "always")], ""), &[("x", &probe)]);
    let p = dir.path();
    locked(p, &[]);
    let elsewhere = tempfile::tempdir().unwrap();
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_DECLARED", "d")
        .env("OUGHTA_UNDECLARED", "u")
        .env("LC_OUGHTA", "lc")
        .env("LANG", "C")
        .env("HOME", elsewhere.path())
        .env("TMPDIR", elsewhere.path())
        .env("OUGHTA_IS_RUNNING", elsewhere.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let dumped = row(&v, "x")["reason"].as_str().unwrap().to_string();
    let vars: Vec<(String, String)> = dumped
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_ascii_uppercase(), v.to_string()))
        .collect();
    let mut allowed = vec![
        "PATH",
        "HOME",
        "LANG",
        "TMPDIR",
        "OUGHTA_DECLARED",
        "OUGHTA_IS_RUNNING",
    ];
    if cfg!(windows) {
        // PROMPT is cmd's own, not passed by oughta.
        allowed.extend([
            "SYSTEMROOT",
            "PATHEXT",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "COMSPEC",
            "PROGRAMDATA",
            "PROMPT",
        ]);
    }
    for (k, _) in &vars {
        assert!(
            allowed.contains(&k.as_str()) || k.starts_with("LC_"),
            "{k} passed: {dumped}"
        );
    }
    let get = |name: &str| {
        vars.iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| panic!("{name} missing: {dumped}"))
    };
    assert_eq!(get("OUGHTA_DECLARED"), "d");
    assert_eq!(get("LC_OUGHTA"), "lc");
    assert_eq!(get("LANG"), "C");
    let elsewhere_str = elsewhere.path().to_string_lossy().to_string();
    assert_eq!(get("HOME"), elsewhere_str);
    assert_eq!(get("TMPDIR"), elsewhere_str);
    get("PATH");
    let running = get("OUGHTA_IS_RUNNING");
    let root = canonical(p).to_string_lossy().to_string();
    assert!(
        running == root || (cfg!(windows) && running.eq_ignore_ascii_case(&root)),
        "{running} is the project root {root}"
    );
    if cfg!(windows) {
        for name in [
            "SYSTEMROOT",
            "PATHEXT",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "COMSPEC",
            "PROGRAMDATA",
        ] {
            get(name);
        }
    }

    // A value that isn't valid Unicode is passed as it is: with such an entry at the end of
    // PATH, the command is still found through PATH and sees that entry.
    let mut path = std::env::var_os("PATH").unwrap();
    path.push(if cfg!(windows) { ";" } else { ":" });
    path.push(not_unicode("oughta-not-unicode"));
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_DECLARED", "d")
        .env("PATH", &path)
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let reason = row(&v, "x")["reason"].as_str().unwrap().to_string();
    assert!(reason.contains("oughta-not-unicode"), "{reason}");
}

/// `/NAME` followed by a part that isn't valid Unicode: a byte that isn't UTF-8 on Unix, an
/// unpaired surrogate on Windows.
fn not_unicode(name: &str) -> std::ffi::OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut bytes = format!("/{name}-").into_bytes();
        bytes.push(0xff);
        std::ffi::OsString::from_vec(bytes)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let mut wide: Vec<u16> = format!("/{name}-").encode_utf16().collect();
        wide.push(0xD800);
        std::ffi::OsString::from_wide(&wide)
    }
}

#[test]
fn other_rig_errors_say_why() {
    let dir = project(
        &spec(&[("x", "always"), ("z", "always"), ("y", "always")], ""),
        &[
            (
                "x",
                &rig("    ctx.create_ctx_for_rig(\"nope\")\n    return Verdict.Pass"),
            ),
            (
                "z",
                &rig("    ctx.create_ctx_for_rig(\"y\")\n    return Verdict.Pass"),
            ),
            ("y", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "z"]);
    let (_, v) = json(p, &["run"]);
    let x = row(&v, "x");
    assert_eq!(x["verdict"], "ERROR");
    assert!(
        x["reason"]
            .as_str()
            .unwrap()
            .contains("`nope` is not a concrete ought in the spec"),
        "{x}"
    );
    let z = row(&v, "z");
    assert_eq!(z["verdict"], "ERROR");
    assert!(
        z["reason"].as_str().unwrap().contains(
            "`y` has drift MISSING, so its rig can't be used: only oughts with drift OK can"
        ),
        "{z}"
    );
}

#[test]
fn boundary_change_reason() {
    let touch = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo x> oughts\\\\touched.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo x > oughts/touched.txt\"]"
    };
    let drill = format!(
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    ctx.run_command({touch})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    );
    // e's drill probe passes and changes nothing.
    const PASSING_DRILL: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = project(
        &spec(
            &[
                ("x", "always"),
                ("y", "always"),
                ("d", "always"),
                ("e", "always"),
            ],
            "",
        ),
        &[
            (
                "x",
                &rig(&format!(
                    "    ctx.run_command({touch})\n    return Verdict.Pass"
                )),
            ),
            ("y", PASSING_RIG),
            ("d", &drill),
            ("e", PASSING_DRILL),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "y"]);
    let o = go(p, &["run"]);
    assert_eq!(o.code, 1);
    for name in ["x", "y"] {
        let (_, after) = line_of(&o.stdout, "✗", "ERROR", name);
        assert_eq!(after[0], "           (boundary modified during the run)");
    }
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    let (_, v) = json(p, &["run"]);
    for name in ["x", "y"] {
        let r = row(&v, name);
        assert_eq!(
            (r["verdict"].as_str(), r["reason"].as_str()),
            (Some("ERROR"), Some("boundary modified during the run"))
        );
    }
    assert!(
        !p.join(".oughta/rigs/y/state/last.json").exists(),
        "nothing recorded"
    );
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    // Every drill and reading of the invocation is ERROR: e's drill probe and y's reading too.
    let o = go(p, &["drill", "d", "e", "y", "--drift", "MISSING"]);
    for name in ["d", "e", "y"] {
        let (_, after) = line_of(&o.stdout, "✗", "ERROR", name);
        assert_eq!(after[0], "           (boundary modified during the run)");
    }
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    let (_, v) = json(p, &["drill", "d", "e", "y", "--drift", "MISSING"]);
    for (name, field) in [("d", "drill"), ("e", "drill"), ("y", "verdict")] {
        let r = row(&v, name);
        assert_eq!(
            (r[field].as_str(), r["reason"].as_str()),
            (Some("ERROR"), Some("boundary modified during the run")),
            "{name}: {v}"
        );
    }
}

#[test]
fn cue_skip_counts_for_boundary_changes() {
    // The cue changes the spec, then says not now; the probe would pass.
    let rig = "def cue(ctx: Context, OUGHTA_FIRE: str = \"\") -> bool:\n    if OUGHTA_FIRE != \"yes\":\n        ctx.run_command([\"git\", \"config\", \"--file\", \"oughts/touched.txt\", \"a.b\", \"c\"])\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let dir = project(&spec(&[("x", "sometimes")], ""), &[("x", rig)]);
    let p = dir.path();
    locked(p, &["x"]);
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_FIRE", "yes")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let last = std::fs::read_to_string(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let (code, v) = json(p, &["run"]);
    let x = row(&v, "x");
    assert_eq!(
        (code, x["verdict"].as_str(), x["reason"].as_str()),
        (1, Some("ERROR"), Some("boundary modified during the run")),
        "{x}"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/rigs/x/state/last.json")).unwrap(),
        last,
        "nothing recorded"
    );
}

#[test]
fn boundary_hashed_before_drift() {
    // `slow` takes its whole 5 seconds to load, so working out drift takes that long; `x` is
    // assessed before it, then its rig is edited while `slow` loads.
    let dir = project(
        &spec(&[("x", "always"), ("slow", "always")], ""),
        &[("x", &fail_rig("locked rig"))],
    );
    let p = dir.path();
    locked(p, &["x"]);
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def spin() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\nN = spin()\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let child = std::process::Command::new(common::bin())
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .args(["run", "--format", "json"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    let out = child.wait_with_output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    // Either x was assessed after the edit (MODIFIED, not read) or the run saw the edit (ERROR):
    // never a PASS of the new rig recorded under the locked rig's hashes.
    let x = row(&v, "x");
    assert_ne!(x["verdict"], "PASS", "{x}");
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded"
    );
}

#[test]
fn run_waiting_for_lock_uses_the_new_lock() {
    // x's first drill case marks that `oughta lock` has started, then takes 2 seconds.
    let (mark, pause) = if cfg!(windows) {
        (
            "[\"cmd\", \"/c\", \"echo x> started.txt\"]",
            "[\"ping\", \"-n\", \"3\", \"127.0.0.1\"]",
        )
    } else {
        (
            "[\"sh\", \"-c\", \"echo x > started.txt\"]",
            "[\"sleep\", \"2\"]",
        )
    };
    let x = |reason: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    if param == 1:\n        ctx.run_command({mark})\n        ctx.run_command({pause})\n        return Verdict.Pass\n    return Verdict.Fail(\"{reason}\")\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    let dir = project(&spec(&[("x", "always")], ""), &[("x", &x("old"))]);
    let p = dir.path();
    locked(p, &[]);
    std::fs::remove_file(p.join("started.txt")).unwrap();
    write(p, ".oughta/rigs/x/rig.star", &x("new"));
    let locking = std::thread::spawn({
        let p = p.to_path_buf();
        move || go(&p, &["lock"])
    });
    let waited = std::time::Instant::now();
    while !p.join("started.txt").exists() {
        assert!(
            waited.elapsed() < Duration::from_secs(30),
            "lock never started"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // This run waits for the lock, then reads x under the lock it wrote.
    let (code, v) = json(p, &["run"]);
    let l = locking.join().unwrap();
    assert_eq!(l.code, 0, "{}{}", l.stdout, l.stderr);
    assert_eq!(
        (code, row(&v, "x")["drift"].as_str()),
        (0, Some("OK")),
        "{v}"
    );
}

#[test]
fn cue_error_is_error_reading() {
    let dir = project(
        &spec(&[("x", "on request"), ("y", "on request")], ""),
        &[
            (
                "x",
                "def cue(ctx: Context) -> bool:\n    fail(\"cue broke\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
            ),
            (
                "y",
                "def cue(ctx: Context) -> bool:\n    return [True][3]\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
            ),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    let (code, v) = json(p, &["run"]);
    assert_eq!(code, 1);
    for (name, why) in [("x", "cue broke"), ("y", "out of bound")] {
        let r = row(&v, name);
        assert_eq!(r["verdict"], "ERROR", "{r}");
        let reason = r["reason"].as_str().unwrap();
        assert!(reason.contains(why) && !reason.contains("probe ran"), "{r}");
        assert!(r["probe_ms"].is_null(), "the probe didn't run: {r}");
    }
}

#[test]
fn usage_line_says_oughta() {
    let dir = tempfile::tempdir().unwrap();
    let usage = |args: &[&str]| -> Vec<String> {
        let o = go(dir.path(), args);
        (o.stdout + &o.stderr)
            .lines()
            .filter(|l| l.starts_with("Usage: "))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(usage(&["--help"]), ["Usage: oughta <COMMAND>"]);
    assert_eq!(usage(&["frobnicate"]), ["Usage: oughta <COMMAND>"]);
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let flag = usage(&[command, "--help"]);
        assert_eq!(flag.len(), 1, "{command}: {flag:?}");
        assert!(
            flag[0].starts_with(&format!("Usage: oughta {command}")),
            "{flag:?}"
        );
        assert_eq!(usage(&["help", command]), flag, "{command}");
    }
    let error = usage(&["run", "--frobnicate"]);
    assert!(
        error.len() == 1 && error[0].starts_with("Usage: oughta run "),
        "{error:?}"
    );
}

#[test]
fn run_json_read_at_as_in_last_json() {
    let dir = project(
        &spec(&[("n", "when asked")], ""),
        &[("n", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 0);
    let last: Value =
        serde_json::from_str(&common::read(p, ".oughta/rigs/n/state/last.json")).unwrap();
    let stored = last["read_at"].as_str().unwrap();
    assert!(stored.ends_with('Z'), "{stored}");
    let (_, v) = json(p, &["run"]);
    assert_eq!(row(&v, "n")["result"], "skipped");
    assert_eq!(row(&v, "n")["read_at"], stored, "{v}");
    // Busy: the same time.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/n/state/.lock"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run"]);
    assert_eq!(row(&v, "n")["result"], "busy");
    assert_eq!(row(&v, "n")["read_at"], stored, "{v}");
    held.unlock().unwrap();
}

#[test]
fn cue_error_has_no_probe_time() {
    let rig = "def cue(ctx: Context) -> bool:\n    fail(\"cue broke\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let dir = project(&spec(&[("n", "when asked")], ""), &[("n", rig)]);
    let p = dir.path();
    locked(p, &[]);
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(n["verdict"], "ERROR", "{n}");
    assert!(n["probe_ms"].is_null() && n["cue_ms"].is_u64(), "{n}");
    let out = go(p, &["run"]).stdout;
    let (line, _) = line_of(&out, "✗", "ERROR", "n");
    assert_eq!(line, "✗ ERROR    n", "{out}");
}

// ---------------------------------------------------------------------------------------------
// Scaling

/// `oughta ARGS` in `p`, asserting it exits with `code` and returns how long it took.
fn timed(p: &Path, args: &[&str], code: i32) -> Duration {
    let start = std::time::Instant::now();
    let out = go(p, args);
    let took = start.elapsed();
    assert_eq!(out.code, code, "{args:?}: {}{}", out.stdout, out.stderr);
    took
}

/// A project with `n` oughts whose rigs only pass, 100 to a file.
fn many_oughts(n: usize) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    for f in 0..n.div_ceil(100) {
        let mut yaml = String::from(
            "intent: A group of statements.

",
        );
        for i in f * 100..((f + 1) * 100).min(n) {
            yaml.push_str(&format!(
                "o{i:04}:
  intent: Statement {i} holds.
  when: always

"
            ));
            write(p, &format!(".oughta/rigs/o{i:04}/rig.star"), PASSING_RIG);
        }
        write(p, &format!("oughts/g{f:02}.yaml"), &yaml);
    }
    dir
}

#[test]
fn own_work_grows_linearly() {
    // Compared on the same machine, so how fast it is doesn't matter: 4 times the oughts take
    // about 4 times as long when the work grows linearly, 16 times when it grows with the square.
    let small = many_oughts(250);
    let large = many_oughts(1000);
    for args in [&["lock"][..], &["run", "--skip-cue"][..], &["status"][..]] {
        let few = timed(small.path(), args, 0);
        let many = timed(large.path(), args, 0);
        assert!(
            many < few * 8 + Duration::from_secs(5),
            "{args:?} took {few:?} for 250 oughts and {many:?} for 1000"
        );
    }
}

#[cfg(unix)]
#[test]
fn many_oughts_under_a_low_open_file_limit() {
    // A run keeps each ought it reads locked, an open file, until it writes the readings: started
    // with a soft limit of 64 open files, it still reads all 100.
    let dir = many_oughts(100);
    let p = dir.path();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let out = std::process::Command::new("sh")
        .args(["-c", "ulimit -S -n 64 && exec \"$0\" run --skip-cue"])
        .arg(common::bin())
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("100 passed"), "{text}");
}

#[test]
fn status_of_a_target_loads_only_its_rigs() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/s.yaml",
        "intent: Two statements.\n\nquick:\n  intent: Quick holds.\n  when: always\n\nslow:\n  intent: Slow holds.\n  when: always\n",
    );
    write(p, ".oughta/rigs/quick/rig.star", PASSING_RIG);
    let (code, text) = lock(p, &[]);
    assert_eq!(code, 1, "only quick is locked: {text}");
    // Loading this rig runs until the 5-second limit.
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n",
    );
    let all = timed(p, &["status"], 0);
    assert!(
        all >= Duration::from_secs(4),
        "loading slow took only {all:?}"
    );
    let took = timed(p, &["status", "quick"], 0);
    assert!(took < Duration::from_secs(4), "status quick took {took:?}");
}

#[test]
fn run_and_lock_of_a_target_load_only_what_it_uses() {
    // quick's probe and drill probe use other by name alone, without loading its rig.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/s.yaml",
        "intent: Three statements.\n\nquick:\n  intent: Quick holds.\n  when: always\n\nother:\n  intent: Other holds.\n  when: always\n\nslow:\n  intent: Slow holds.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/quick/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    ctx.create_ctx_for_rig(\"other\")\n    return Verdict.Pass\n\ndef drill(ctx: Context, param: int) -> Verdict:\n    ctx.create_ctx_for_rig(\"other\")\n    if param == 2:\n        return Verdict.Fail(\"two\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(drill, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    write(p, ".oughta/rigs/other/rig.star", PASSING_RIG);
    let (code, text) = lock(p, &[]);
    assert_eq!(code, 1, "only quick and other are locked: {text}");
    // Loading this rig runs until the 5-second limit.
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n",
    );
    for command in ["lock", "run"] {
        let all = timed(p, &[command], 1);
        assert!(
            all >= Duration::from_secs(4),
            "{command}: loading slow took only {all:?}"
        );
        let took = timed(p, &[command, "quick"], 0);
        assert!(
            took < Duration::from_secs(4),
            "{command} quick took {took:?}"
        );
    }
}
