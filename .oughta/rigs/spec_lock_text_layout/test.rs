use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{lock, read};

#[test]
fn spec_lock_text_layout() {
    let dir = project_with(&[]);
    let p = dir.path();
    std::fs::remove_file(p.join("oughts/top.yaml")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(
        read(p, ".oughta/oughta.lock"),
        "format_version: 2\noughts: {}\n"
    );

    let dir = project_with(&["zeta", "alpha", "a_b", "a1"]);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let text = read(p, ".oughta/oughta.lock");
    assert!(!text.contains('\r') && text.ends_with('\n'), "{text:?}");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["format_version: 2", "oughts:"]);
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
        hash(entry[2], "checked_hash");
        hash(entry[3], "rig_hash");
    }
    // Locking again with nothing changed leaves the same bytes.
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(read(p, ".oughta/oughta.lock"), text);
}
