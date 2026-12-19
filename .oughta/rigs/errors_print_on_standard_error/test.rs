use crate::common;
use common::output;

#[test]
fn errors_print_on_standard_error() {
    let dir = tempfile::tempdir().unwrap();
    let cases: [&[&str]; 6] = [
        &["run"],
        &["drill"],
        &["status"],
        &["lock"],
        &["history"],
        &["help", "nope"],
    ];
    for args in cases {
        let (code, out, err) = output(dir.path(), args);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out, "", "{args:?}: nothing on standard output");
        assert_eq!(err.lines().count(), 1, "{args:?}: {err}");
        let code = if args[0] == "help" { "E0105" } else { "E0101" };
        assert!(err.starts_with(&format!("{code}: ")), "{args:?}: {err}");
    }
}
