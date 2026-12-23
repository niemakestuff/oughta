use crate::common;
use common::{PASSING_RIG, oughta, write};

#[test]
fn hash_ignores_only_project_gitignores() {
    let outer = tempfile::tempdir().unwrap();
    let o = outer.path();
    // Ignore rules above the project root and outside its .gitignore files.
    write(o, ".gitignore", "*.star\nnotes.txt\n");
    write(o, ".git/info/exclude", "notes.txt\n");
    write(o, "xdg/git/ignore", "notes.txt\n");
    let p = &o.join("proj");
    std::fs::create_dir_all(p).unwrap();
    let cmd = |args: &[&str]| {
        oughta(p)
            .env("XDG_CONFIG_HOME", o.join("xdg"))
            .args(args)
            .output()
            .unwrap()
    };
    assert!(
        cmd(&["init", "--agents-md", "no", "--ci-setup", "none"])
            .status
            .success()
    );
    write(p, ".git/info/exclude", "notes.txt\n");
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".gitignore", ".oughta/rigs/x/tmp/\n");
    write(p, ".oughta/rigs/x/.gitignore", "scratch.txt\n");
    write(p, ".oughta/shared/rust/.gitignore", "target/\n");
    let out = cmd(&["lock"]);
    assert!(out.status.success(), "{out:?}");
    let drift = || {
        let out = cmd(&["status", "--format", "json"]);
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        v["oughts"][1]["drift"].as_str().unwrap().to_string()
    };
    assert_eq!(
        drift(),
        "OK",
        "rig.star counts though a parent ignores *.star"
    );
    // The project's own .gitignore files, at any depth, are honored.
    write(p, ".oughta/rigs/x/tmp/out.txt", "x");
    write(p, ".oughta/rigs/x/scratch.txt", "x");
    write(p, ".oughta/shared/rust/target/debug/build.txt", "x");
    assert_eq!(drift(), "OK");
    // Nor is the git index: a tracked file a project .gitignore matches is still skipped.
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(p)
            .env("XDG_CONFIG_HOME", o.join("xdg"))
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "-f", ".oughta/rigs/x/scratch.txt"]);
    git(&["commit", "-q", "-m", "track an ignored file"]);
    write(p, ".oughta/rigs/x/scratch.txt", "edited");
    assert_eq!(drift(), "OK");
    // Nothing else is: a file ignored only from outside still counts.
    write(p, ".oughta/rigs/x/notes.txt", "x");
    assert_eq!(drift(), "MODIFIED");
}

/// A project in a subfolder of a git repository, with no .git of its own: git reads the
/// repository root's .gitignore for it, but rig_hash doesn't.
#[test]
fn hash_ignores_repository_root_gitignore() {
    let outer = tempfile::tempdir().unwrap();
    let o = outer.path();
    let out = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(o)
        .env("XDG_CONFIG_HOME", o.join("xdg"))
        .output()
        .unwrap();
    assert!(out.status.success(), "git init: {out:?}");
    write(
        o,
        ".gitignore",
        "*.star
notes.txt
",
    );
    let p = &o.join("proj");
    std::fs::create_dir_all(p).unwrap();
    let cmd = |args: &[&str]| {
        oughta(p)
            .env("XDG_CONFIG_HOME", o.join("xdg"))
            .args(args)
            .output()
            .unwrap()
    };
    assert!(
        cmd(&["init", "--agents-md", "no", "--ci-setup", "none"])
            .status
            .success()
    );
    write(
        p,
        "oughts/t.yaml",
        "intent: t
x:
  intent: X.
  checked: always
",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    let out = cmd(&["lock"]);
    assert!(out.status.success(), "{out:?}");
    let drift = || {
        let out = cmd(&["status", "--format", "json"]);
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        v["oughts"][1]["drift"].as_str().unwrap().to_string()
    };
    assert_eq!(
        drift(),
        "OK",
        "rig.star counts though the repository root ignores *.star"
    );
    write(p, ".oughta/rigs/x/notes.txt", "x");
    assert_eq!(drift(), "MODIFIED");
}
