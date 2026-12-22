use crate::helpers::cli_and_workflows::*;

#[test]
fn audit_nested_fields_exact() {
    assert_eq!(check_log(LOG).0, 0, "the base log is valid");
    // Finding 1 resolves finding 2 of the same log.
    let full = LOG
        .replace(
            "  harness: Claude Code\n",
            "  harness: Claude Code\n  reasoning_effort: high\n  subagents: none\n",
        )
        .replace(
            "    status: new\n",
            "    status: resolved\n    earlier: 20261217T084700Z-k3f9#2\n",
        )
        + "  - id: 2\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n";
    let (code, err) = check_log(&full);
    assert_eq!(code, 0, "the optional fields are allowed: {err}");
    let entry = "{ intent_hash: a, checked_hash: b, rig_hash: c }";
    let cases = [
        // agent
        (
            LOG.replace(
                "  harness: Claude Code\n",
                "  harness: Claude Code\n  host: x\n",
            ),
            "host",
        ),
        (LOG.replace("  model: claude-opus-5-5\n", ""), "model"),
        (LOG.replace("  harness: Claude Code\n", ""), "harness"),
        // an entry under oughts
        (
            LOG.replace(
                entry,
                "{ intent_hash: a, checked_hash: b, rig_hash: c, path: x }",
            ),
            "path",
        ),
        (
            LOG.replace(entry, "{ intent_hash: a, checked_hash: b }"),
            "rig_hash",
        ),
        (
            LOG.replace(entry, "{ checked_hash: b, rig_hash: c }"),
            "intent_hash",
        ),
        (
            LOG.replace(entry, "{ intent_hash: a, rig_hash: c }"),
            "checked_hash",
        ),
        // a finding
        (
            LOG.replace("    kind: OK\n", "    kind: OK\n    severity: low\n"),
            "severity",
        ),
        (LOG.replace("    ought: login_rate_limited\n", ""), "ought"),
        (
            LOG.replace("    evidence: Checks every part of the intent.\n", ""),
            "evidence",
        ),
        (
            LOG.replace("    suggested_fix: \"\"\n", ""),
            "suggested_fix",
        ),
        (LOG.replace("    status: new\n", ""), "status"),
        (LOG.replace("  - id: 1\n    ought:", "  - ought:"), "id"),
        (LOG.replace("    kind: OK\n", ""), "kind"),
    ];
    for (text, field) in cases {
        assert_e0601(&text, field);
    }
}
