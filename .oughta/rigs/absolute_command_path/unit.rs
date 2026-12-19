use super::unit_helpers::*;

#[test]
fn absolute_command_path() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    let file = script(elsewhere.path(), "sub/tool", "absolute");
    let absolute = elsewhere.path().join(file);
    let absolute = absolute.to_string_lossy();
    let out = run_in(root.path(), &[&absolute], Some(empty.path()), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "absolute");
}
