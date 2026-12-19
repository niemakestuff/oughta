//! The run area: oughta's own errors, flags, the human and JSON output of `run`, `drill` and
//! `status`, commands and readings. Each test backs the ought of the same name.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/run_behaviors.rs"]
mod helpers;

use helpers::*;

use std::time::Duration;

use common::{PASSING_RIG, lock, oughta, write};

// ---------------------------------------------------------------- errors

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

// ---------------------------------------------------------------- flags

// ---------------------------------------------------------------- human output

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

// ---------------------------------------------------------------- JSON output

// ---------------------------------------------------------------- commands and readings

// ---------------------------------------------------------------------------------------------
// Scaling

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
