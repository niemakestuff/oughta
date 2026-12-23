use crate::helpers::docs_behaviors::*;

#[test]
fn audit_optional_fields_and_nullable_commit() {
    // Every optional field present.
    let full = LOG
        .replace(
            "initiated_by:",
            "reason: before the 2.0 release\ninitiated_by:",
        )
        .replace(
            "harness: Claude Code",
            "harness: Claude Code\n  reasoning_effort: high\n  subagents: none",
        )
        .replace("findings:", "notes: \"\"\nfindings:")
        .replace(
            "finished: true",
            "finished: false\nunfinished_reason: ran out of time",
        );
    assert_valid(&[(NAME, &full)]);
    // `commit` may be null, but not left out.
    assert_valid(&[(NAME, &LOG.replace("commit: 4f2a9c1e", "commit: null"))]);
    assert_valid(&[(NAME, &LOG.replace("commit: 4f2a9c1e", "commit: ~"))]);
    assert_code(
        &[(NAME, &LOG.replace("commit: 4f2a9c1e\n", ""))],
        "E0601",
        &[NAME, "commit"],
    );
    // Every other field is required.
    for field in [
        "kind:",
        "scope:",
        "initiated_by:",
        "  model:",
        "  harness:",
        "ended_at:",
        "finished:",
        "summary:",
        "    ought:",
        "    evidence:",
        "    suggested_fix:",
    ] {
        let text: String = LOG
            .lines()
            .filter(|l| !l.starts_with(field))
            .map(|l| format!("{l}\n"))
            .collect();
        let name = field.trim().trim_end_matches(':');
        assert_code(&[(NAME, &text)], "E0601", &[NAME, name]);
    }
    // The same for fields whose value spans lines, and a finding's id, kind and status.
    let without = |key: &str| -> String {
        let mut lines = LOG.lines().peekable();
        let mut text = String::new();
        while let Some(l) = lines.next() {
            if l.starts_with(key) {
                // Its nested lines go too.
                while lines.peek().is_some_and(|n| n.starts_with("  ")) {
                    lines.next();
                }
            } else {
                text.push_str(&format!("{l}\n"));
            }
        }
        text
    };
    for (name, text) in [
        ("started_at", without("started_at:")),
        ("agent", without("agent:")),
        ("environment", without("environment:")),
        ("oughts", without("oughts:")),
        ("findings", without("findings:")),
        ("id", LOG.replace("  - id: 1\n    ought:", "  - ought:")),
        ("kind", LOG.replace("    kind: OK\n", "")),
        ("status", LOG.replace("    status: new\n", "")),
    ] {
        assert_ne!(text, LOG, "{name}");
        assert_code(&[(NAME, &text)], "E0601", &[NAME, &format!("`{name}`")]);
    }
}
