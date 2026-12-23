use super::CommandErrorKind;
use super::unit_helpers::*;

/// Linux refuses to start a file held open for writing: started again once it's closed.
#[test]
fn busy_command_file_retried() {
    let root = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    let hello = script(root.path(), "sub/busy", "hello");
    let writer = std::fs::OpenOptions::new()
        .write(true)
        .open(root.path().join(&hello))
        .unwrap();
    let closer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        drop(writer);
    });
    let out = run_in(root.path(), &[&hello], Some(empty.path()), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "hello");
    closer.join().unwrap();
}

/// A file still busy after half a second: the command couldn't start.
#[test]
fn busy_command_file_given_up_after_half_a_second() {
    let root = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    let hello = script(root.path(), "sub/busy", "hello");
    let writer = std::fs::OpenOptions::new()
        .write(true)
        .open(root.path().join(&hello))
        .unwrap();
    let started = std::time::Instant::now();
    let result = run_in(root.path(), &[&hello], Some(empty.path()), 10000);
    let took = started.elapsed();
    drop(writer);
    let error = result.expect_err("a busy file doesn't start");
    assert_eq!(
        error.kind,
        CommandErrorKind::CouldNotStart,
        "{}",
        error.message
    );
    assert!(
        took >= std::time::Duration::from_millis(400)
            && took < std::time::Duration::from_millis(1500),
        "tried for {took:?}"
    );
}
