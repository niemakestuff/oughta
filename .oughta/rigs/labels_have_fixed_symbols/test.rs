use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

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
        .replace(
            "w.\n  checked: always\n",
            "w.\n  checked: always\n  wip: true\n",
        ),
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
