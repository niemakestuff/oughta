use crate::helpers::run_behaviors::*;

#[test]
fn output_shown_without_v_only_for_failures() {
    let drill = |verdict: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    print(\"said by the drill\")\n    {verdict}\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    let dir = project(
        &spec(
            &[
                ("p", "always"),
                ("f", "always"),
                ("u", "always"),
                ("e", "always"),
                ("dp", "always"),
                ("df", "always"),
                ("de", "always"),
            ],
            "",
        ),
        &[
            (
                "p",
                &rig("    print(\"said by p\")\n    return Verdict.Pass"),
            ),
            (
                "f",
                &rig("    print(\"said by f\")\n    return Verdict.Fail(\"bad\")"),
            ),
            (
                "u",
                &rig("    print(\"said by u\")\n    return Verdict.Unknown(\"unsure\")"),
            ),
            ("e", &rig("    print(\"said by e\")\n    fail(\"boom\")")),
            (
                "dp",
                &drill("return Verdict.Pass if param == 1 else Verdict.Fail(\"no\")"),
            ),
            ("df", &drill("return Verdict.Pass")),
            ("de", &drill("fail(\"broke\")")),
        ],
    );
    let p = dir.path();
    let o = go(p, &["run", "p", "f", "u", "e", "--drift", "MISSING"]);
    assert!(
        o.stdout.contains("said by f") && o.stdout.contains("said by e"),
        "{}",
        o.stdout
    );
    assert!(
        !o.stdout.contains("said by p") && !o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    let o = go(p, &["drill", "--drift", "MISSING"]);
    assert!(
        o.stdout.contains("said by f") && o.stdout.contains("said by e"),
        "{}",
        o.stdout
    );
    assert!(
        !o.stdout.contains("said by p") && !o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    // The lines under the line starting with `head`, up to the next ought's line.
    let under = |out: &str, head: &str| -> String {
        out.lines()
            .skip_while(|l| !l.starts_with(head))
            .skip(1)
            .take_while(|l| l.starts_with(' '))
            .collect::<Vec<_>>()
            .join("\n")
    };
    for head in ["✗ DRILL FAIL df", "✗ ERROR      de"] {
        assert!(
            under(&o.stdout, head).contains("said by the drill"),
            "{head}: {}",
            o.stdout
        );
    }
    assert!(
        o.stdout.contains("✓ DRILL PASS dp") && under(&o.stdout, "✓ DRILL PASS dp").is_empty(),
        "{}",
        o.stdout
    );
    // With -v, every one shows its output.
    let o = go(p, &["run", "p", "u", "--drift", "MISSING", "-v"]);
    assert!(
        o.stdout.contains("said by p") && o.stdout.contains("said by u"),
        "{}",
        o.stdout
    );
    let o = go(p, &["drill", "dp", "--drift", "MISSING", "-v"]);
    assert!(o.stdout.contains("said by the drill"), "{}", o.stdout);
}
