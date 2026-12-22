use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, lock, oughta, write};

#[test]
fn only_ok_read_by_default() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nok:\n  intent: Ok.\n  checked: always\nmiss:\n  intent: Miss.\n  checked: always\nstale:\n  intent: Stale.\n  checked: always\nmodified:\n  intent: Modified.\n  checked: always\n";
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("miss:\n  intent: Miss.\n  checked: always\n", ""),
    );
    for name in ["ok", "stale", "modified"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("Stale.", "Stale, changed."),
    );
    write(p, ".oughta/rigs/miss/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/modified/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    for (name, drift) in [
        ("miss", "MISSING"),
        ("stale", "STALE"),
        ("modified", "MODIFIED"),
    ] {
        assert!(line_of(&text, name).contains(drift), "{text}");
        assert!(
            text.contains(&format!(
                "To run it anyway: oughta run {name} --skip-cue --drift {drift}"
            )),
            "{text}"
        );
        assert_eq!(readings(p, name), 0, "{name} read");
    }
    assert_eq!(readings(p, "ok"), 1);
    // --drift adds statuses to what's read.
    let (code, rows) = run(p, &["--drift", "MODIFIED,MISSING"]);
    assert_eq!(code, 1, "drifted oughts never count as passing");
    assert_eq!(rows["modified"]["verdict"], "PASS");
    assert_eq!(rows["miss"]["verdict"], "PASS");
    assert_eq!(rows["stale"]["result"], "not_run");
    assert_eq!(readings(p, "stale"), 0);
    let (code, rows) = run(p, &["--drift", "STALE"]);
    assert_eq!(code, 1, "drifted oughts never count as passing");
    assert_eq!(rows["stale"]["verdict"], "PASS");
    assert_eq!(readings(p, "stale"), 1);
    assert_eq!(rows["modified"]["result"], "not_run");
}
