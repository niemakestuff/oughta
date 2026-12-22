use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{PASSING_RIG, lock, oughta, read, write};

#[test]
fn lock_entry_names_are_ought_names() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: x\nchecked: always\n");
    write(p, ".oughta/rigs/a/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    let good = read(p, ".oughta/oughta.lock");
    let entry: String = good
        .lines()
        .skip(3)
        .take(3)
        .map(|l| format!("{l}\n"))
        .collect();
    // An entry named like a path would make the orphan removal delete outside .oughta/rigs/,
    // and one that needs quotes would be rewritten as a lock nobody can read.
    for name in [
        "\"../../oughts\"",
        "\"..\"",
        "\"a: b\"",
        "\"a/b\"",
        "\"#x\"",
        "\"Foo\"",
        "\"\"",
    ] {
        let damaged = format!("{good}  {name}:\n{entry}");
        write(p, ".oughta/oughta.lock", &damaged);
        for args in [
            &["status"][..],
            &["run"],
            &["drill"],
            &["history"],
            &["lock"],
            &["lock", "a"],
        ] {
            let out = oughta(p).args(args).output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{name} {args:?}: {out:?}");
            assert!(stderr.starts_with("E0502: "), "{name}: {stderr}");
            assert!(
                stderr.contains("is not a valid ought name"),
                "{name}: {stderr}"
            );
        }
        assert!(p.join("oughts/a.yaml").is_file(), "{name}");
        assert!(p.join(".oughta/rigs/a/rig.star").is_file(), "{name}");
        assert_eq!(read(p, ".oughta/oughta.lock"), damaged, "{name}");
    }
}

#[test]
fn lock_entry_names_checked() {
    // An entry named `../shared` would make `oughta lock` delete `.oughta/shared/` as an orphan.
    for name in ["../shared", "Shared", "a/b", ""] {
        let dir = project_with(&["one"]);
        let p = dir.path();
        write(p, ".oughta/shared/keep.star", "KEEP = 1\n");
        let entry = ENTRY.replace("  one:", &format!("  \"{name}\":"));
        let text = format!("format_version: 2\noughts:\n{entry}");
        write(p, ".oughta/oughta.lock", &text);
        let expected = format!(
            "E0502: .oughta/oughta.lock is damaged: `{name}` is not a valid ought name. It's written only by oughta: restore it from version control, then run `oughta lock`"
        );
        let (code, _, err) = run(p, &["status"]);
        assert_eq!((code, err.trim_end()), (2, expected.as_str()), "{name:?}");
        let (code, out) = lock(p, &[]);
        assert_eq!((code, out.trim_end()), (2, expected.as_str()), "{name:?}");
        assert!(p.join(".oughta/shared/keep.star").is_file(), "{name:?}");
        assert_eq!(read(p, ".oughta/oughta.lock"), text, "{name:?}");
    }
}
