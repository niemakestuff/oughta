use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn state_of_each_rig_must_be_ignored() {
    // Three rigs, so a check of only the first or last folder listed misses the middle one.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\na:\n  intent: A.\n  checked: always\nx:\n  intent: X.\n  checked: always\nz:\n  intent: Z.\n  checked: always\n",
    );
    for name in ["a", "x", "z"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    let gitignore = read(p, ".oughta/.gitignore");
    // One rig's state un-ignored, by a rule in .oughta/ or in the rig folder.
    for name in ["x", "z"] {
        for (file, text) in [
            (
                ".oughta/.gitignore".to_string(),
                format!("{gitignore}!/rigs/{name}/state/\n"),
            ),
            (
                format!(".oughta/rigs/{name}/.gitignore"),
                "!state/\n".to_string(),
            ),
        ] {
            write(p, &file, &text);
            for args in [
                &["run", "--drift", "MODIFIED"][..],
                &["drill", "--drift", "MODIFIED"],
            ] {
                let (code, out, err) = cmd(p, args);
                assert_eq!(code, 2, "{file} {args:?}: {out}");
                assert!(err.starts_with("E0702: "), "{file} {args:?}: {err}");
            }
            std::fs::remove_file(p.join(&file)).unwrap();
            write(p, ".oughta/.gitignore", &gitignore);
        }
    }
    assert_eq!(cmd(p, &["run"]).0, 0);
}
