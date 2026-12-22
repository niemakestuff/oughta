use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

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
            .replace(
                "w.\n  checked: always\n",
                "w.\n  checked: always\n  wip: true\n",
            )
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
