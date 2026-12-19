//! The lock's format and what `rig_hash` covers (sections 3.2 and 3.3).

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/lock_format.rs"]
mod helpers;

use common::{PASSING_RIG, lock, oughta, read, write};

#[test]
fn lock_entry_names_are_ought_names() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: x\nwhen: always\n");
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
