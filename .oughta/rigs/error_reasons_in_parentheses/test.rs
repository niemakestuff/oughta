use crate::common;
use crate::helpers::run_behaviors::*;
use common::write;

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
