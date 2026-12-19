use super::unit_helpers::*;
use super::*;

#[test]
fn command_paths_relative_to_project_root() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    let hello = script(root.path(), "sub/hello", "hello");
    let out = run_in(root.path(), &[&hello], Some(empty.path()), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "hello");
    if cfg!(windows) {
        let back = hello.replace('/', "\\");
        let out = run_in(root.path(), &[&back], Some(empty.path()), 10000).unwrap();
        assert_eq!(out.standard_output.trim(), "hello");
    }
    // A path is never looked up on PATH, even where PATH has it.
    let other = script(elsewhere.path(), "sub/other", "other");
    let err = run_in(root.path(), &[&other], Some(elsewhere.path()), 10000).unwrap_err();
    assert_eq!(err.kind, CommandErrorKind::NotFound, "{err:?}");
}
