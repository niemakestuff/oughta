use crate::common;
use common::{oughta, output, write};

#[test]
fn help_needs_no_project() {
    let empty = tempfile::tempdir().unwrap();
    let broken = tempfile::tempdir().unwrap();
    let p = broken.path();
    write(p, ".oughta/oughta.lock", "<<<<<<< HEAD\n");
    write(p, "oughts/a.yaml", "intent: [\n");
    write(p, ".oughta/audits/bad.yaml", "nope: 1\n");
    oughta(p).arg("status").assert().code(2);
    for dir in [empty.path(), p] {
        for args in [
            &["help"][..],
            &["help", "agents"],
            &["help", "E0601"],
            &["help", "run"],
        ] {
            let (code, out, err) = output(dir, args);
            assert_eq!(code, 0, "oughta {args:?}: {err}");
            assert!(!out.is_empty());
        }
    }
}
