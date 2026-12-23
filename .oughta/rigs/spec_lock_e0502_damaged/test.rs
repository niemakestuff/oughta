use crate::helpers::spec_behaviors::*;

#[test]
fn spec_lock_e0502_damaged() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    // Each damaged lock is E0502, with the reason, which says what's wrong, then the fix.
    let damaged = |text: &str| {
        let err = lock_error(text);
        let reason = err
            .strip_prefix("E0502: .oughta/oughta.lock is damaged: ")
            .and_then(|rest| rest.strip_suffix(fix))
            .and_then(|rest| rest.strip_suffix(". "))
            .unwrap_or_else(|| panic!("{text:?}: {err}"))
            .to_string();
        assert!(!reason.is_empty(), "{text:?}: {err}");
        reason
    };
    let ccc = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let good = format!("format_version: 2\noughts:\n{ENTRY}");
    let rig_hash_line = format!("    rig_hash: \"{ccc}\"\n");
    for (text, says) in [
        ("format_version: [1\n".to_string(), "line 1"),
        ("oughts: {}\n".to_string(), "missing field `format_version`"),
        (
            "format_version: 2\nformat_version: 2\noughts: {}\n".to_string(),
            "duplicate mapping key `format_version`",
        ),
        (
            "format_version: 2\noughts: {}\nmade_at: today\n".to_string(),
            "unknown field `made_at`",
        ),
        (
            format!("{good}    path: rigs/one\n"),
            "unknown field `path`",
        ),
        (good.replace(&rig_hash_line, ""), "missing field `rig_hash`"),
        // A repeated ought, and a repeated hash within one.
        (format!("{good}{ENTRY}"), "duplicate mapping key `one`"),
        (
            format!("{good}{rig_hash_line}"),
            "duplicate mapping key `rig_hash`",
        ),
        (
            "format_version: 0\noughts: {}\n".to_string(),
            "format_version 0 doesn't exist",
        ),
    ] {
        let reason = damaged(&text);
        assert!(reason.contains(says), "{text:?}: {reason}");
    }
    // A bad value in any one of the three hashes, the other two valid, names that field.
    for field in ["intent_hash", "checked_hash", "rig_hash"] {
        for bad in [
            "sha256:CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC",
            "sha256:ccc",
            "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            "sha1:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        ] {
            let text = good
                .lines()
                .map(|line| {
                    let field_line = format!("    {field}: ");
                    match line.strip_prefix(&field_line) {
                        Some(_) => format!("{field_line}\"{bad}\""),
                        None => line.to_string(),
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                + "\n";
            assert_ne!(text, good);
            assert_eq!(
                damaged(&text),
                format!("`{field}` of `one` is not a sha256 hash"),
                "{text}"
            );
        }
    }
}
