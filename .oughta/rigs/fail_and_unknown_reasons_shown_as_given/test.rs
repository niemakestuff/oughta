use crate::helpers::run_behaviors::*;

#[test]
fn fail_and_unknown_reasons_shown_as_given() {
    let dir = project(
        &spec(&[("f", "always"), ("u", "always")], ""),
        &[
            ("f", &fail_rig("the (first) thing is off")),
            ("u", &rig("    return Verdict.Unknown(\"can't tell\")")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    for args in [&["run"][..], &["run", "-v"], &["drill"], &["drill", "-v"]] {
        let o = go(p, args);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "f");
        assert_eq!(
            after[0], "           the (first) thing is off",
            "{args:?}: {}",
            o.stdout
        );
        let (_, after) = line_of(&o.stdout, "?", "UNKNOWN", "u");
        assert_eq!(after[0], "           can't tell", "{args:?}: {}", o.stdout);
    }
}
