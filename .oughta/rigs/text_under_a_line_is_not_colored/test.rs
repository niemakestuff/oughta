use crate::common;
use crate::helpers::run_behaviors::*;
use common::oughta;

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
