use super::*;

#[test]
fn lock_version_whole_number() {
    match Lock::parse("format_version: 0\noughts: {}\n") {
        Err(e @ Error::LockDamaged(_)) => assert_eq!(
            e.to_string(),
            "E0502: .oughta/oughta.lock is damaged: format_version 0 doesn't exist. It's written only by oughta: restore it from version control, then run `oughta lock`"
        ),
        other => panic!("{other:?}"),
    }
    for version in ["\"2\"", "'2'", "2.0", "-2", "two"] {
        let text = format!("format_version: {version}\noughts: {{}}\n");
        assert!(
            matches!(Lock::parse(&text), Err(Error::LockDamaged(_))),
            "{version}"
        );
    }
    assert_eq!(
        Lock::parse("format_version: 2\noughts: {}\n").unwrap(),
        Lock::default()
    );
}
