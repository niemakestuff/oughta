use crate::helpers::spec_behaviors::*;

#[test]
fn spec_lock_e0502_plain_messages() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    assert_eq!(
        lock_error("format_version: 2\nformat_version: 2\noughts: {}\n"),
        format!(
            "E0502: .oughta/oughta.lock is damaged: line 2: duplicate mapping key `format_version` is not allowed here. {fix}"
        )
    );
    let unknown = ENTRY.replace("    rig_hash", "    rig_hash_x");
    assert_eq!(
        lock_error(&format!("format_version: 2\noughts:\n{unknown}")),
        format!(
            "E0502: .oughta/oughta.lock is damaged: line 6: unknown field `rig_hash_x`, expected one of `intent_hash`, `checked_hash`, `rig_hash`. {fix}"
        )
    );
    // A lock that isn't UTF-8 is damaged too, not a file oughta couldn't read.
    let dir = project_with(&["one"]);
    let p = dir.path();
    std::fs::write(
        p.join(".oughta/oughta.lock"),
        b"format_version: 2\noughts: {}\n\xff\n",
    )
    .unwrap();
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(
        err.trim_end(),
        format!("E0502: .oughta/oughta.lock is damaged: line 3: not UTF-8 text. {fix}")
    );
}
