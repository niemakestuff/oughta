use crate::common;
use crate::helpers::run::*;
use common::{lock, oughta, write};

#[test]
fn g20_exit_zero_means_verified() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    let p = dir.path();
    assert_eq!(run(p, &[]).0, 0);
    // A MISSING ought that passes still exits 1.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &probe_rig("", "    return Verdict.Pass", 3000),
    );
    let (code, rows) = run(p, &["--drift", "MISSING"]);
    assert_eq!((code, rows["y"]["verdict"].as_str()), (1, Some("PASS")));
    // Not eligible: reported with how to run it anyway.
    let out = oughta(p).arg("run").output().unwrap();
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("To run it anyway: oughta run y --skip-cue --drift MISSING")
    );
    // --drift rejects what can't run.
    let out = oughta(p)
        .args(["run", "--drift", "BROKEN"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0106"));
    // Nothing that counts: 0, unless targets were given.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nwip: true\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    lock(p, &[]);
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing checked"));
    let out = oughta(p).args(["run", "x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing checked: all targets are WIP"));
    // drill: DRILL PASS with drift OK exits 0; DRILL FAIL exits 1; a MISSING ought whose drill
    // passes still exits 1.
    let drilled = |cases: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
        )
    };
    let dir = setup("always", &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"));
    let p = dir.path();
    let (code, v) = common::json(p, &["drill"]);
    assert_eq!(
        (code, v["oughts"][0]["drill"].as_str()),
        (0, Some("DRILL PASS"))
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drilled("[(1, Verdict.Fail), (2, Verdict.Pass)]"),
    );
    let (code, v) = common::json(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(
        (code, v["oughts"][0]["drill"].as_str()),
        (1, Some("DRILL FAIL"))
    );
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"),
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"),
    );
    let (code, v) = common::json(p, &["drill", "--drift", "MISSING"]);
    assert_eq!(code, 1);
    for row in v["oughts"].as_array().unwrap() {
        assert_eq!(row["drill"], "DRILL PASS", "{row}");
    }
}
