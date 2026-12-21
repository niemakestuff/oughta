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
