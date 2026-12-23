use crate::common;
use common::{oughta, write};

/// Escape sequences a crafted project can put in its text: a window title, a screen clear and an
/// unclosed color, as YAML escapes.
const YAML_TEXT: &str = "\\e]0;title\\a\\e[2J\\e[31mred";

/// What's left of it once control characters are dropped.
const SHOWN: &str = "red";

fn has_control(text: &str) -> bool {
    text.contains(|c: char| c.is_control() && c != '\n' && c != '\t')
}

/// `oughta ARGS` where colors go through (CLICOLOR_FORCE, as on a terminal).
fn colored(p: &std::path::Path, args: &[&str]) -> std::process::Output {
    oughta(p)
        .args(args)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap()
}

#[test]
fn project_text_shown_without_control_characters() {
    // An intent and a checked in the lock's summary of requirement changes.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        &format!("intent: \"{YAML_TEXT} intent\"\nchecked: \"{YAML_TEXT} when\"\n"),
    );
    write(
        p,
        ".oughta/rigs/a/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    let out = colored(p, &["lock"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(
        stdout.contains(&format!("a: {SHOWN} intent (checked: {SHOWN} when)")),
        "{stdout:?}"
    );
    assert!(!has_control(&stdout), "{stdout:?}");

    // A rig folder's name, in status. A C1 control character, which every file system takes.
    std::fs::create_dir_all(p.join(".oughta/rigs/x\u{9b}2Jy")).unwrap();
    write(p, ".oughta/rigs/x\u{9b}2Jy/rig.star", "X = 1\n");
    let out = colored(p, &["status"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    // The line itself is colored: only the name loses its control character.
    assert!(stdout.contains("ORPHAN   x2Jy"), "{stdout:?}");
    assert!(!stdout.contains('\u{9b}'), "{stdout:?}");
    // JSON keeps the name as it is.
    let out = colored(p, &["status", "--format", "json"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        stdout.contains("x\u{9b}2Jy") || stdout.contains("x\\u009b2Jy"),
        "{stdout:?}"
    );

    // An audit log's file name, quoted by an error about its content.
    write(p, ".oughta/audits/x\u{9b}2Jy.yaml", "format_version: 1\n");
    let out = colored(p, &["status"]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.starts_with("E0601: "), "{stderr:?}");
    assert!(stderr.contains(".oughta/audits/x2Jy.yaml"), "{stderr:?}");
    assert!(!has_control(&stderr), "{stderr:?}");
    std::fs::remove_dir_all(p.join(".oughta/audits")).unwrap();

    // A key an error message quotes from the spec; JSON keeps every character.
    write(
        p,
        "oughts/a.yaml",
        &format!("intent: x\n\"{YAML_TEXT}\": 1\n"),
    );
    let out = colored(p, &["status"]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.starts_with("E0303: "), "{stderr:?}");
    assert!(stderr.contains(&format!("`{SHOWN}`")), "{stderr:?}");
    assert!(!has_control(&stderr), "{stderr:?}");
    let out = colored(p, &["status", "--format", "json"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(stdout.contains("\\u001b[2J"), "{stdout:?}");
}
