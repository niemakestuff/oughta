use super::unit_helpers::*;
use super::*;

#[test]
fn command_error_messages() {
    let dir = tempfile::tempdir().unwrap();
    let err = run_in(dir.path(), &["no-such-oughta-command"], None, 1000).unwrap_err();
    assert_eq!(err.kind, CommandErrorKind::NotFound);
    assert_eq!(
        err.message,
        "command `no-such-oughta-command` not found on PATH"
    );
    // A path isn't looked up on PATH.
    let mut missing = vec!["./no-such-oughta-command", "sub/no-such-oughta-command"];
    if cfg!(windows) {
        missing.push("sub\\no-such-oughta-command");
    }
    for program in missing {
        let err = run_in(dir.path(), &[program], None, 1000).unwrap_err();
        assert_eq!(err.kind, CommandErrorKind::NotFound);
        assert_eq!(err.message, format!("command `{program}` not found"));
    }
    // A file that isn't a program.
    std::fs::create_dir_all(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub/data.txt"), "data\n").unwrap();
    let err = run_in(dir.path(), &["sub/data.txt"], None, 1000).unwrap_err();
    assert_eq!(err.kind, CommandErrorKind::CouldNotStart, "{err:?}");
    assert!(
        err.message.starts_with("couldn't start `sub/data.txt`: ") && err.message.len() > 32,
        "{err:?}"
    );
    let sleep: &[&str] = if cfg!(windows) {
        &["powershell", "-NoProfile", "-Command", "Start-Sleep 10"]
    } else {
        &["sleep", "10"]
    };
    let err = run_in(dir.path(), sleep, None, 300).unwrap_err();
    assert_eq!(err.kind, CommandErrorKind::TimedOut);
    assert_eq!(
        err.message,
        format!("`{}` didn't finish within 300 ms", sleep[0])
    );
}
