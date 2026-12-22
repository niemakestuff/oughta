use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

const ONE: &str = "A PASS with drift doesn't count until locked: review the rig, then: oughta lock";
const EACH: &str =
    "A PASS with drift doesn't count until locked: review each rig, then: oughta lock NAME";

fn last(text: &str) -> &str {
    text.lines().last().unwrap_or_default()
}

#[test]
fn pass_with_drift_hint() {
    // Two MISSING oughts that pass, one that fails, one whose drill passes.
    let dir = project(
        &spec(
            &[
                ("a", "always"),
                ("b", "always"),
                ("c", "always"),
                ("d", "always"),
            ],
            "",
        ),
        &[
            ("a", PASSING_RIG),
            ("b", PASSING_RIG),
            ("c", &fail_rig("no")),
            ("d", DRILL_RIG),
        ],
    );
    let p = dir.path();
    write(p, "flag.txt", "");
    // Several passed: each rig, NAME.
    let o = go(p, &["run", "a", "b", "c", "--drift", "MISSING"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    assert_eq!(last(&o.stdout), EACH, "{}", o.stdout);
    assert_eq!(o.stdout.matches("doesn't count").count(), 1, "{}", o.stdout);
    // One passed: its name.
    let o = go(p, &["run", "a", "c", "--drift", "MISSING"]);
    assert_eq!(last(&o.stdout), format!("{ONE} a"), "{}", o.stdout);
    // None passed: the summary is last.
    let o = go(p, &["run", "c", "--drift", "MISSING"]);
    assert!(!o.stdout.contains("doesn't count"), "{}", o.stdout);
    assert!(last(&o.stdout).starts_with("1 missing · "), "{}", o.stdout);
    // Not read with --drift: none either.
    let o = go(p, &["run", "a"]);
    assert!(!o.stdout.contains("doesn't count"), "{}", o.stdout);
    // drill: DRILL PASS.
    let o = go(p, &["drill", "d", "--drift", "MISSING"]);
    assert_eq!(o.code, 1, "{}", o.stdout);
    assert_eq!(
        last(&o.stdout),
        "A DRILL PASS with drift doesn't count until locked: review the rig, then: oughta lock d",
        "{}",
        o.stdout
    );
    // After the summary's own hint, when both are shown.
    let o = go(p, &["run", "a", "b", "--drift", "MISSING"]);
    assert_eq!(last(&o.stdout), EACH, "{}", o.stdout);
    locked(p, &["a", "b"]);
    touch_rig(p, "a");
    let o = go(p, &["run", "--drift", "MODIFIED"]);
    let lines: Vec<&str> = o.stdout.lines().collect();
    assert_eq!(lines[lines.len() - 1], format!("{ONE} a"), "{}", o.stdout);
    assert!(
        lines[lines.len() - 2].starts_with("To run one anyway: "),
        "{}",
        o.stdout
    );
    // Locked and passing: none.
    locked(p, &["a"]);
    let o = go(p, &["run", "a", "b"]);
    assert_eq!(o.code, 0, "{}", o.stdout);
    assert!(!o.stdout.contains("doesn't count"), "{}", o.stdout);
}
