use super::*;

#[test]
fn lock_version_whole_number() {
    match Lock::parse("version: 0\noughts: {}\n") {
        Err(e @ Error::LockDamaged(_)) => assert_eq!(
            e.to_string(),
            "E0502: .oughta/oughta.lock is damaged: version 0 doesn't exist. It's written only by oughta: restore it from version control, then run `oughta lock`"
        ),
        other => panic!("{other:?}"),
    }
    for version in ["\"1\"", "'1'", "1.0", "-1", "one"] {
        let text = format!("version: {version}\noughts: {{}}\n");
        assert!(
            matches!(Lock::parse(&text), Err(Error::LockDamaged(_))),
            "{version}"
        );
    }
    assert_eq!(
        Lock::parse("version: 1\noughts: {}\n").unwrap(),
        Lock::default()
    );
}
