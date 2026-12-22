use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn boundary_change_reason() {
    let touch = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo x> oughts\\\\touched.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo x > oughts/touched.txt\"]"
    };
    let drill = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    ctx.run_command({touch})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    );
    // e's drill probe passes and changes nothing.
    const PASSING_DRILL: &str = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = project(
        &spec(
            &[
                ("x", "always"),
                ("y", "always"),
                ("d", "always"),
                ("e", "always"),
            ],
            "",
        ),
        &[
            (
                "x",
                &rig(&format!(
                    "    ctx.run_command({touch})\n    return Verdict.Pass"
                )),
            ),
            ("y", PASSING_RIG),
            ("d", &drill),
            ("e", PASSING_DRILL),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "y"]);
    let o = go(p, &["run"]);
    assert_eq!(o.code, 1);
    for name in ["x", "y"] {
        let (_, after) = line_of(&o.stdout, "✗", "ERROR", name);
        assert_eq!(after[0], "           (boundary modified during the run)");
    }
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    let (_, v) = json(p, &["run"]);
    for name in ["x", "y"] {
        let r = row(&v, name);
        assert_eq!(
            (r["verdict"].as_str(), r["reason"].as_str()),
            (Some("ERROR"), Some("boundary modified during the run"))
        );
    }
    assert!(
        !p.join(".oughta/rigs/y/state/last.json").exists(),
        "nothing recorded"
    );
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    // Every drill and reading of the invocation is ERROR: e's drill probe and y's reading too.
    let o = go(p, &["drill", "d", "e", "y", "--drift", "MISSING"]);
    for name in ["d", "e", "y"] {
        let (_, after) = line_of(&o.stdout, "✗", "ERROR", name);
        assert_eq!(after[0], "           (boundary modified during the run)");
    }
    std::fs::remove_file(p.join("oughts/touched.txt")).unwrap();
    let (_, v) = json(p, &["drill", "d", "e", "y", "--drift", "MISSING"]);
    for name in ["d", "e", "y"] {
        let r = row(&v, name);
        // d and e are drilled, y read: it has no drill probe.
        let kind = common::drill_outcome(r).or(r["verdict"].as_str());
        assert_eq!(
            (kind, r["reason"].as_str()),
            (Some("ERROR"), Some("boundary modified during the run")),
            "{name}: {v}"
        );
    }
}
