use super::*;

#[test]
fn interrupt_before_writing_writes_nothing() {
    // The flag is read as the readings are about to be written, after the final boundary
    // hash: an interrupt up to then writes nothing.
    let dir = tempfile::tempdir().unwrap();
    let project = Project {
        root: dir.path().to_path_buf(),
    };
    let pending = Pending {
        name: "x".into(),
        hashes: LockEntry {
            intent_hash: "i".into(),
            checked_hash: "w".into(),
            rig_hash: "r".into(),
        },
        reading: Some(state::ReadingRecord {
            kind: VerdictKind::Pass,
            reason: String::new(),
            probe_ms: Some(1),
            read_at: jiff::Timestamp::now(),
            printed: String::new(),
            outside_tests: Vec::new(),
        }),
        cue_ms: None,
        store: None,
    };
    let last = project.state_dir("x").join("last.json");
    let interrupted = std::sync::atomic::AtomicBool::new(true);
    let result = write_readings(&project, &[&pending], &interrupted);
    assert!(matches!(result, Err(Error::Interrupted)), "{result:?}");
    assert!(!last.exists());
    interrupted.store(false, Ordering::SeqCst);
    write_readings(&project, &[&pending], &interrupted).unwrap();
    assert!(last.exists());
}
