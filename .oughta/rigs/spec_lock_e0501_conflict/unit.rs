use super::*;

#[test]
fn damaged_locks_are_refused() {
    let conflict = "version: 1\n<<<<<<< HEAD\noughts: {}\n=======\n>>>>>>> b\n";
    assert!(matches!(Lock::parse(conflict), Err(Error::LockConflict)));
    assert!(matches!(
        Lock::parse("version: 1\nextra: 1\n"),
        Err(Error::LockDamaged(_))
    ));
    let bad_hash =
        "version: 1\noughts:\n  a:\n    intent_hash: x\n    when_hash: x\n    rig_hash: x\n";
    assert!(matches!(Lock::parse(bad_hash), Err(Error::LockDamaged(_))));
    assert!(matches!(
        Lock::parse("version: 99\noughts: {}\n"),
        Err(Error::LockNewer { found: 99, .. })
    ));
}
