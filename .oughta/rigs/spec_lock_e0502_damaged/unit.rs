use super::*;

#[test]
fn damaged_locks_are_refused() {
    let conflict = "format_version: 2\n<<<<<<< HEAD\noughts: {}\n=======\n>>>>>>> b\n";
    assert!(matches!(Lock::parse(conflict), Err(Error::LockConflict)));
    assert!(matches!(
        Lock::parse("format_version: 2\nextra: 1\n"),
        Err(Error::LockDamaged(_))
    ));
    let bad_hash = "format_version: 2\noughts:\n  a:\n    intent_hash: x\n    checked_hash: x\n    rig_hash: x\n";
    assert!(matches!(Lock::parse(bad_hash), Err(Error::LockDamaged(_))));
    assert!(matches!(
        Lock::parse("format_version: 99\noughts: {}\n"),
        Err(Error::LockNewer { found: 99, .. })
    ));
}
