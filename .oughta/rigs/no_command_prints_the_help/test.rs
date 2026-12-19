use crate::common;
use common::output;

#[test]
fn no_command_prints_the_help() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &[]);
    let (_, help, _) = output(dir.path(), &["--help"]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(out, "", "nothing on standard output");
    assert_eq!(err.trim_end(), help.trim_end());
}
