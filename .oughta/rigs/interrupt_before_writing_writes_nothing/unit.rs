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
        store: Some(serde_json::json!(1)),
    };
    let state = project.state_dir("x");
    let files = ["last.json", "history.jsonl", "store.json"];
    let nothing_written = || files.iter().all(|f| !state.join(f).exists());
    let interrupted = std::sync::atomic::AtomicBool::new(true);
    let result = write_readings(&project, &[&pending], &interrupted);
    assert!(matches!(result, Err(Error::Interrupted)), "{result:?}");
    assert!(nothing_written());
    // As run ends: an interrupt while it hashes the boundary the second time writes nothing.
    interrupted.store(false, Ordering::SeqCst);
    let result = write_unless_modified(
        &project,
        &[&pending],
        "same",
        || {
            interrupted.store(true, Ordering::SeqCst);
            "same".to_string()
        },
        &interrupted,
    );
    assert!(matches!(result, Err(Error::Interrupted)), "{result:?}");
    assert!(nothing_written());
    // A boundary modified during the run writes nothing either.
    interrupted.store(false, Ordering::SeqCst);
    let result = write_unless_modified(
        &project,
        &[&pending],
        "before",
        || "after".to_string(),
        &interrupted,
    );
    assert!(matches!(result, Ok(true)), "{result:?}");
    assert!(nothing_written());
    // Without either, the readings are written.
    let result = write_unless_modified(
        &project,
        &[&pending],
        "same",
        || "same".to_string(),
        &interrupted,
    );
    assert!(matches!(result, Ok(false)), "{result:?}");
    assert!(files.iter().all(|f| state.join(f).exists()), "{files:?}");
}
