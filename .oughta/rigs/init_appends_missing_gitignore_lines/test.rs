use crate::common;
use common::{output, read, write};

#[test]
fn init_appends_missing_gitignore_lines() {
    let dir = common::project();
    let p = dir.path();
    // As git reads them: trailing spaces don't count, but leading ones make another line.
    write(
        p,
        ".oughta/.gitignore",
        "custom\nrun.lock  \n  rigs/*/state/",
    );
    let (_, out, _) = output(p, &["init"]);
    assert!(
        out.contains("Updated .oughta/.gitignore (keeps rig state and run.lock out of git)\n"),
        "{out}"
    );
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\nrun.lock  \n  rigs/*/state/\nrigs/*/state/\n"
    );
    let (_, out, _) = output(p, &["init"]);
    assert!(!out.contains(".gitignore"), "{out}");

    // A CRLF file stays CRLF.
    write(p, ".oughta/.gitignore", "custom\r\nrun.lock");
    output(p, &["init"]);
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\r\nrun.lock\r\nrigs/*/state/\r\n"
    );

    // A leading byte order mark, as some Windows editors write, hides no line.
    let marked = "\u{feff}rigs/*/state/\nrun.lock\n";
    write(p, ".oughta/.gitignore", marked);
    let (_, out, _) = output(p, &["init"]);
    assert!(!out.contains(".gitignore"), "{out}");
    assert_eq!(read(p, ".oughta/.gitignore"), marked);
}
