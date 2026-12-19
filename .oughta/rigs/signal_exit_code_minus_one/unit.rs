use super::unit_helpers::*;

#[test]
fn signal_exit_code_minus_one() {
    let dir = tempfile::tempdir().unwrap();
    // An exit code is passed through as it is.
    let exit3: &[&str] = if cfg!(windows) {
        &["cmd", "/c", "exit 3"]
    } else {
        &["sh", "-c", "exit 3"]
    };
    assert_eq!(run_in(dir.path(), exit3, None, 10000).unwrap().exit_code, 3);
    // Only Unix kills by signal; a Windows process always has an exit code.
    if cfg!(unix) {
        let killed = run_in(dir.path(), &["sh", "-c", "kill -9 $$"], None, 10000).unwrap();
        assert_eq!(killed.exit_code, -1);
    }
}
