use crate::helpers::run::*;

#[test]
fn returned_values_map_to_verdicts() {
    let cases = [
        ("    return Verdict.Pass", 0, "PASS", ""),
        ("    return Verdict.Fail(\"too big\")", 1, "FAIL", "too big"),
        (
            "    return Verdict.Unknown(\"offline\")",
            1,
            "UNKNOWN",
            "offline",
        ),
        ("    fail(\"boom\")", 1, "ERROR", "boom"),
        (
            "    return Verdict.Fail(\"\")",
            1,
            "ERROR",
            "non-empty reason",
        ),
        (
            "    return Verdict.Unknown(\"\")",
            1,
            "ERROR",
            "non-empty reason",
        ),
        (
            "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(r.value.standard_output)",
            1,
            "ERROR",
            "value",
        ),
    ];
    for (body, code, verdict, reason) in cases {
        let dir = setup("always", &probe_rig("", body, 3000));
        let (c, v, r) = verdict_of(dir.path());
        assert_eq!((c, v.as_str()), (code, verdict), "{body}: {r}");
        assert!(r.contains(reason), "{body}: {r}");
    }
}
