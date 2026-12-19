use crate::common;
use crate::helpers::layout::*;
use common::{PASSING_RIG, oughta, write};

#[test]
fn no_git_needed() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    // An empty PATH: no git, no shell, nothing but oughta itself.
    let empty = tempfile::tempdir().unwrap();
    let bare = |args: &[&str]| {
        oughta(p)
            .env("PATH", empty.path())
            .args(args)
            .output()
            .unwrap()
    };
    let out = bare(&["init", "--agents-md", "no", "--ci-setup", "none"]);
    assert!(out.status.success(), "{out:?}");
    write(p, "oughts/t.yaml", SPEC);
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/x/.gitignore", "scratch.txt\n");
    write(p, ".gitignore", "*.tmp\n");
    let out = bare(&["lock"]);
    assert!(out.status.success(), "{out:?}");
    // The .gitignore files are read directly: ignored files never count.
    write(p, ".oughta/rigs/x/scratch.txt", "x");
    write(p, ".oughta/rigs/x/notes.tmp", "x");
    let out = bare(&["status", "--format", "json"]);
    assert!(out.status.success(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][1]["name"], "x");
    assert_eq!(v["oughts"][1]["drift"], "OK", "{v}");
    let out = bare(&["run"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let out = bare(&["drill"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    // A file that isn't ignored still counts.
    write(p, ".oughta/rigs/x/kept.txt", "x");
    let out = bare(&["status", "--format", "json"]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][1]["drift"], "MODIFIED", "{v}");
}
