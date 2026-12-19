use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn state_of_each_rig_must_be_ignored() {
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let gitignore = read(p, ".oughta/.gitignore");
    // One rig's state un-ignored, by a rule in .oughta/ or in the rig folder.
    for (file, text) in [
        (
            ".oughta/.gitignore",
            format!("{gitignore}!/rigs/x/state/\n"),
        ),
        (".oughta/rigs/x/.gitignore", "!state/\n".to_string()),
    ] {
        write(p, file, &text);
        for args in [
            &["run", "--drift", "MODIFIED"][..],
            &["drill", "--drift", "MODIFIED"],
        ] {
            let (code, out, err) = cmd(p, args);
            assert_eq!(code, 2, "{file} {args:?}: {out}");
            assert!(err.starts_with("E0702: "), "{file} {args:?}: {err}");
        }
        std::fs::remove_file(p.join(file)).unwrap();
        write(p, ".oughta/.gitignore", &gitignore);
    }
    assert_eq!(cmd(p, &["run"]).0, 0);
}
