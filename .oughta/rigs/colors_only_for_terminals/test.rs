use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, oughta, write};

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
        &text.replace(
            "w.\n  checked: always\n",
            "w.\n  checked: always\n  wip: true\n",
        ),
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
