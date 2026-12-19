use crate::common;
use common::output;

#[test]
fn usage_errors_are_plain_text() {
    let dir = common::project();
    for (args, wrong, flag) in [
        (
            &["run", "--format", "json", "--drift", "bogus"][..],
            "bogus",
            "--drift <LIST>",
        ),
        (
            &["drill", "--format", "json", "--drift", "nope"][..],
            "nope",
            "--drift <LIST>",
        ),
        (
            &["status", "--format", "json", "--depth", "x"][..],
            "x",
            "--depth <N>",
        ),
        (
            &["history", "--format", "json", "-n", "many"][..],
            "many",
            "-n <N>",
        ),
    ] {
        let (code, out, err) = output(dir.path(), args);
        assert_eq!(code, 2, "{args:?}: {err}");
        assert!(out.is_empty(), "{args:?} printed {out}");
        assert!(
            err.starts_with(&format!("error: invalid value '{wrong}' for '{flag}'")),
            "{err}"
        );
    }
    // The allowed values are listed.
    let (_, _, err) = output(dir.path(), &["run", "--drift", "bogus"]);
    assert!(
        err.contains("[possible values: OK, WIP, MISSING, STALE, MODIFIED, BROKEN, ORPHAN]"),
        "{err}"
    );
}
