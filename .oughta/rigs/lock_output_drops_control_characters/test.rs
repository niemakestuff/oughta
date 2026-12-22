use crate::common;
use common::{oughta, write};

#[test]
fn lock_output_drops_control_characters() {
    // An unclosed color, a screen clear, a cursor move, a carriage return, a backspace and a
    // bell, in a drill case's reason, a drill probe's fail() and a rig's top level.
    let text = "\\x1b[31mred\\x1b[2J\\x1b[Hcleared\\rback\\x08space\\x07bell\\ttab";
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: t.\n\nmismatch:\n  intent: m.\n  checked: always\n\nfails:\n  intent: f.\n  checked: always\n\nbroken:\n  intent: b.\n  checked: always\n",
    );
    let rig = |body: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    write(
        p,
        ".oughta/rigs/mismatch/rig.star",
        &rig(&format!("    return Verdict.Fail(\"{text}\")")),
    );
    write(
        p,
        ".oughta/rigs/fails/rig.star",
        &rig(&format!("    fail(\"{text}\")")),
    );
    write(
        p,
        ".oughta/rigs/broken/rig.star",
        &format!("X = fail(\"{text}\")\n\ndef main() -> Rig:\n    return Rig()\n"),
    );
    // Where colors go through (CLICOLOR_FORCE, as on a terminal).
    let out = oughta(p)
        .arg("lock")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for name in ["mismatch", "fails", "broken"] {
        let line = stdout
            .lines()
            .find(|l| l.starts_with(&format!("✗ not locked: {name} — ")))
            .unwrap_or_else(|| panic!("{name}: no refusal line: {stdout:?}"));
        assert!(
            line.contains("redclearedbackspacebell\ttab"),
            "{name}: {line:?} in {stdout:?}"
        );
    }
    assert!(
        !stdout.contains(|c: char| c.is_control() && c != '\n' && c != '\t'),
        "{stdout:?}"
    );
}
