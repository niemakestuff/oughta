//! The spec loader, the lock file, prose and file hashing, the project root and the
//! E01xx, E03xx and E05xx errors, one test per `spec_*` ought.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/spec_behaviors.rs"]
mod helpers;

use helpers::*;

// --- spec_errors ---

// --- spec_loading ---

// --- targets ---

// --- spec_lock_file ---

#[test]
fn yaml_read_one_way() {
    // A second document, nesting past 64 levels and a file too large to read are worded the
    // same way in the spec, the lock and an audit log, never in the parser's own words.
    let several = "holds one YAML document; this one has several";
    let too_deep = "nested more than 64 levels deep";
    let too_large = "too large to read";
    let deep = format!("{}{}", "[".repeat(70), "]".repeat(70));
    // Maps of three fields under `key`, with far more aliases than anchors, as in a file built to
    // expand: 149 aliases of one anchor.
    // The second field is the one a lock entry has, or the one an audit log's entry has.
    let large = |key: &str, hash: &str| {
        let mut text = format!("{key}:\n  o0: {{ intent_hash: &a a, {hash}: *a, rig_hash: *a }}\n");
        for n in 1..50 {
            text.push_str(&format!(
                "  o{n}: {{ intent_hash: *a, {hash}: *a, rig_hash: *a }}\n"
            ));
        }
        text
    };
    let parser_words = ["limits", "breach", "budget", "multiple found", "Depth"];

    // The spec.
    for (text, message) in [
        (
            "intent: a\nchecked: always\n---\nintent: b\n".to_string(),
            format!("a spec file {several}"),
        ),
        (
            format!("intent: a\nchecked: always\nnotes: {deep}\n"),
            format!("{too_deep}; flatten it, or move child oughts into a directory of their own"),
        ),
        (
            format!(
                "intent: a\nchecked: always\n{}",
                large("notes", "checked_hash")
            ),
            format!("{too_large}; split it into smaller files"),
        ),
    ] {
        assert_at_a_line(
            &file_error(&text),
            "E0301: oughts/a.yaml:",
            &format!(": {message}"),
        );
    }

    // The lock.
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    for (text, message) in [
        (
            "format_version: 2\noughts: {}\n---\nformat_version: 2\n".to_string(),
            format!("the lock {several}"),
        ),
        (
            format!("format_version: 2\n{}", large("oughts", "checked_hash")),
            too_large.to_string(),
        ),
    ] {
        assert_at_a_line(
            &lock_error(&text),
            "E0502: .oughta/oughta.lock is damaged: line ",
            &format!(": {message}. {fix}"),
        );
    }
    // Nothing in a lock nests deep: a deep value is the wrong type before it's too deep.
    let err = lock_error(&format!("format_version: 2\noughts:\n  one: {deep}\n"));
    assert!(err.starts_with("E0502: "), "{err}");
    assert!(!parser_words.iter().any(|w| err.contains(w)), "{err}");

    // An audit log.
    const NAME: &str = "20261217T084700Z-k3f9.yaml";
    let log = "format_version: 1\nkind: formal\nscope: [billing]\ninitiated_by: ci\nagent: { model: m, harness: h }\nstarted_at: 2026-12-17T08:47:00Z\nended_at: 2026-12-17T09:12:41Z\nfinished: true\ncommit: null\nenvironment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }\nsummary: s\nfindings: []\n";
    let audit_error =
        |text: &str| status_error(&[(&format!(".oughta/audits/{NAME}"), text.as_bytes())]);
    let audit_fix = "Fix it; `oughta help audit` lists the fields";
    for (text, message) in [
        (
            format!("{log}oughts: {{}}\n---\n{log}oughts: {{}}\n"),
            format!("an audit log {several}"),
        ),
        (
            format!("{log}{}", large("oughts", "checked_hash")),
            too_large.to_string(),
        ),
    ] {
        assert_at_a_line(
            &audit_error(&text),
            &format!("E0601: .oughta/audits/{NAME}:"),
            &format!(": not a valid audit log: {message}. {audit_fix}"),
        );
    }
    let err = audit_error(&format!("{log}oughts: {{}}\nnotes: {deep}\n"));
    assert!(err.starts_with("E0601: "), "{err}");
    assert!(!parser_words.iter().any(|w| err.contains(w)), "{err}");
}

// --- spec_hashing ---

// --- spec_project ---
