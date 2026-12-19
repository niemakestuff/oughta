//! The spec loader, the lock file, prose and file hashing, the project root and the
//! E01xx, E03xx and E05xx errors, one test per `spec_*` ought.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/spec_behaviors.rs"]
mod helpers;

use helpers::*;

use common::{PASSING_RIG, lock, read, write};

// --- spec_errors ---

// --- spec_loading ---

// --- targets ---

// --- spec_lock_file ---

#[test]
fn spec_lock_text_layout() {
    let dir = project_with(&[]);
    let p = dir.path();
    std::fs::remove_file(p.join("oughts/top.yaml")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(read(p, ".oughta/oughta.lock"), "version: 1\noughts: {}\n");

    let dir = project_with(&["zeta", "alpha", "a_b", "a1"]);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let text = read(p, ".oughta/oughta.lock");
    assert!(!text.contains('\r') && text.ends_with('\n'), "{text:?}");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["version: 1", "oughts:"]);
    let hash = |line: &str, field: &str| {
        let value = line
            .strip_prefix(&format!("    {field}: \""))
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or_else(|| panic!("{field}: {line}"));
        let hex = value.strip_prefix("sha256:").unwrap();
        assert!(
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{line}"
        );
    };
    let entries: Vec<&[&str]> = lines[2..].chunks(4).collect();
    assert_eq!(entries.len(), 4, "{text}");
    for (entry, name) in entries.iter().zip(["a1", "a_b", "alpha", "zeta"]) {
        assert_eq!(entry[0], format!("  {name}:"));
        hash(entry[1], "intent_hash");
        hash(entry[2], "when_hash");
        hash(entry[3], "rig_hash");
    }
    // Locking again with nothing changed leaves the same bytes.
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(read(p, ".oughta/oughta.lock"), text);
}

#[test]
fn spec_lock_e0501_conflict() {
    let message = "E0501: .oughta/oughta.lock has merge-conflict markers. Resolve the conflict (keep either side), then run `oughta lock`";
    for marker in ["<<<<<<< HEAD", "=======", ">>>>>>> theirs"] {
        let text = format!("version: 1\noughts:\n{ENTRY}{marker}\n");
        assert_eq!(lock_error(&text), message, "{marker}");
    }
}

#[test]
fn spec_lock_e0502_damaged() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    let damaged = |text: &str| {
        let err = lock_error(text);
        assert!(
            err.starts_with("E0502: .oughta/oughta.lock is damaged: "),
            "{text:?}: {err}"
        );
        assert!(err.ends_with(fix), "{text:?}: {err}");
        err
    };
    let good = format!("version: 1\noughts:\n{ENTRY}");
    for text in [
        "version: [1\n".to_string(),
        "oughts: {}\n".to_string(),
        "version: 1\nversion: 1\noughts: {}\n".to_string(),
        "version: 1\noughts: {}\nmade_at: today\n".to_string(),
        format!("{good}    path: rigs/one\n"),
        good.replace("    rig_hash: \"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc\"\n", ""),
    ] {
        damaged(&text);
    }
    let err = damaged("version: 0\noughts: {}\n");
    assert!(err.contains("version 0 doesn't exist"), "{err}");
    for bad in [
        "sha256:CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC",
        "sha256:ccc",
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "sha1:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
    ] {
        let text = good.replace(
            "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            bad,
        );
        let err = damaged(&text);
        assert!(
            err.contains("`rig_hash` of `one` is not a sha256 hash"),
            "{err}"
        );
    }
}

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
    let large = |key: &str| {
        let mut text =
            format!("{key}:\n  o0: {{ intent_hash: &a a, when_hash: *a, rig_hash: *a }}\n");
        for n in 1..50 {
            text.push_str(&format!(
                "  o{n}: {{ intent_hash: *a, when_hash: *a, rig_hash: *a }}\n"
            ));
        }
        text
    };
    let parser_words = ["limits", "breach", "budget", "multiple found", "Depth"];

    // The spec.
    for (text, message) in [
        (
            "intent: a\nwhen: always\n---\nintent: b\n".to_string(),
            format!("a spec file {several}"),
        ),
        (
            format!("intent: a\nwhen: always\nnotes: {deep}\n"),
            format!("{too_deep}; flatten it, or move child oughts into a directory of their own"),
        ),
        (
            format!("intent: a\nwhen: always\n{}", large("notes")),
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
            "version: 1\noughts: {}\n---\nversion: 1\n".to_string(),
            format!("the lock {several}"),
        ),
        (
            format!("version: 1\n{}", large("oughts")),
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
    let err = lock_error(&format!("version: 1\noughts:\n  one: {deep}\n"));
    assert!(err.starts_with("E0502: "), "{err}");
    assert!(!parser_words.iter().any(|w| err.contains(w)), "{err}");

    // An audit log.
    const NAME: &str = "20261217T084700Z-k3f9.yaml";
    let log = "kind: formal\nscope: [billing]\ninitiated_by: ci\nagent: { model: m, harness: h }\nstarted_at: 2026-12-17T08:47:00Z\nended_at: 2026-12-17T09:12:41Z\nfinished: true\ncommit: null\nenvironment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }\nsummary: s\nfindings: []\n";
    let audit_error =
        |text: &str| status_error(&[(&format!(".oughta/audits/{NAME}"), text.as_bytes())]);
    let audit_fix = "Fix it; `oughta help audit` lists the fields";
    for (text, message) in [
        (
            format!("{log}oughts: {{}}\n---\n{log}oughts: {{}}\n"),
            format!("an audit log {several}"),
        ),
        (format!("{log}{}", large("oughts")), too_large.to_string()),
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

#[test]
fn spec_lock_e0503_newer() {
    assert_eq!(
        lock_error("version: 2\noughts: {}\n"),
        "E0503: .oughta/oughta.lock has version 2, but this oughta reads versions up to 1. Install a newer oughta"
    );
    assert!(lock_error("version: 7\nfuture_field: x\n").starts_with("E0503: "));
    // Above what 32 bits hold: still newer, not damaged.
    assert_eq!(
        lock_error("version: 4294967296\n"),
        "E0503: .oughta/oughta.lock has version 4294967296, but this oughta reads versions up to 1. Install a newer oughta"
    );
}

#[test]
fn lock_entry_names_checked() {
    // An entry named `../shared` would make `oughta lock` delete `.oughta/shared/` as an orphan.
    for name in ["../shared", "Shared", "a/b", ""] {
        let dir = project_with(&["one"]);
        let p = dir.path();
        write(p, ".oughta/shared/keep.star", "KEEP = 1\n");
        let entry = ENTRY.replace("  one:", &format!("  \"{name}\":"));
        let text = format!("version: 1\noughts:\n{entry}");
        write(p, ".oughta/oughta.lock", &text);
        let expected = format!(
            "E0502: .oughta/oughta.lock is damaged: `{name}` is not a valid ought name. It's written only by oughta: restore it from version control, then run `oughta lock`"
        );
        let (code, _, err) = run(p, &["status"]);
        assert_eq!((code, err.trim_end()), (2, expected.as_str()), "{name:?}");
        let (code, out) = lock(p, &[]);
        assert_eq!((code, out.trim_end()), (2, expected.as_str()), "{name:?}");
        assert!(p.join(".oughta/shared/keep.star").is_file(), "{name:?}");
        assert_eq!(read(p, ".oughta/oughta.lock"), text, "{name:?}");
    }
}

// --- spec_hashing ---

#[test]
fn spec_prose_hash_golden() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: >\n    Café   au\n    lait.\n  when: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(locked(p, "one", "when_hash"), ALWAYS_HASH);
    assert_eq!(
        locked(p, "one", "intent_hash"),
        sha256("Café au lait.".as_bytes())
    );
}

// --- spec_project ---
