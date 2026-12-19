use crate::helpers::run_behaviors::*;

#[test]
fn printed_output_block() {
    let dir = project(
        &spec(&[("x", "always"), ("y", "always"), ("z", "always")], ""),
        &[
            (
                "x",
                &rig("    print(\"a\\n  b\\n\\n\")\n    return Verdict.Fail(\"bad\")"),
            ),
            (
                "y",
                &rig("    print(\"  \\n\")\n    return Verdict.Fail(\"bad\")"),
            ),
            ("z", &rig("    print(\"fine\")\n    return Verdict.Pass")),
        ],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        let o = go(p, &[command]);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "x");
        assert_eq!(
            after[..4],
            [
                "           bad",
                "           output:",
                "             a",
                "               b"
            ],
            "{command}: {}",
            o.stdout
        );
        assert!(after[4].starts_with("✗ FAIL     y"), "{}", o.stdout);
        let (_, after) = line_of(&o.stdout, "✗", "FAIL", "y");
        assert_eq!(after[0], "           bad", "{}", o.stdout);
        assert!(after[1].starts_with("✓ PASS"), "blank output isn't shown");
        // A passing ought's output only with -v.
        assert!(!o.stdout.contains("fine"), "{}", o.stdout);
        let o = go(p, &[command, "z", "-v"]);
        let (_, after) = line_of(&o.stdout, "✓", "PASS", "z");
        assert_eq!(after[..2], ["           output:", "             fine"]);
    }
}
