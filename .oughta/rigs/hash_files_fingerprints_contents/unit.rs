use super::*;
use crate::hash::{ContentError, Ignores, hash_contents, project_files};

#[test]
fn hash_files_stops_when_out_of_time() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    let ignores = Ignores::new(dir.path());
    let files = project_files(dir.path(), &ignores, Path::new(".")).expect("found");
    assert_eq!(files.len(), 1);
    assert!(matches!(
        hash_contents(&files, Instant::now()),
        Err(ContentError::OutOfTime)
    ));
    let later = Instant::now() + Duration::from_secs(60);
    assert!(hash_contents(&files, later).is_ok());
    // Nothing to read takes no time.
    assert!(hash_contents(&[], Instant::now()).is_ok());
    // What a rig sees: out of time, `ctx.hash_files` gives Err of kind TimedOut.
    let context = |deadline: Instant| CtxInner {
        role: ContextRole::Probe,
        ought_name: "x".into(),
        root: dir.path().to_path_buf(),
        env: Arc::new(ReadingEnv {
            project_root: dir.path().to_path_buf(),
            now: TimeData::local(jiff::Timestamp::UNIX_EPOCH),
            tracker: Arc::new(ProcessTracker::default()),
            minimal_env: Vec::new(),
            other_rigs: None,
            in_drill: false,
            fixtures: None,
            outside_tests: Mutex::default(),
        }),
        deadline: Arc::new(Mutex::new(deadline)),
        declared_env: Vec::new(),
        previous: None,
        store: Arc::new(Mutex::new(StoreSlot::default())),
        store_ty: None,
        store_records: Vec::new(),
        writable: false,
        loaded: Arc::new(LoadedRigs::default()),
    };
    let paths = ["a.txt".to_string()];
    let late = hash_files(&context(Instant::now()), &paths).unwrap();
    assert!(
        matches!(&late, Err(e) if e.kind == CommandErrorKind::TimedOut),
        "{late:?}"
    );
    let in_time = hash_files(&context(later), &paths).unwrap();
    assert!(in_time.is_ok_and(|d| d.starts_with("sha256:")));
}
