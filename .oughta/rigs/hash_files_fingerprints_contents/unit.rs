use super::*;
use std::time::{Duration, Instant};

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
}
