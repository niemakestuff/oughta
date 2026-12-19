//! Platforms, prerequisites and the project layout (sections 2 and 3).

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::{PASSING_RIG, drift_of, lock, oughta, read, write};

const SPEC: &str = "intent: t\nx:\n  intent: X.\n  when: always\n";

/// Every file under `root` (relative, with `/`) and its contents.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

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

#[test]
fn project_root_found_walking_up() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/t.yaml", SPEC);
    let deep = p.join("src/a/b");
    std::fs::create_dir_all(&deep).unwrap();
    let out = oughta(&deep).arg("status").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains(" x "));
    // The nearest .oughta/ wins: a nested project is its own project.
    std::fs::create_dir_all(p.join("src/inner/.oughta")).unwrap();
    std::fs::create_dir_all(p.join("src/inner/x")).unwrap();
    let out = oughta(&p.join("src/inner/x"))
        .arg("status")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing to show"));
    // No .oughta/ anywhere above: an error.
    let lone = tempfile::tempdir().unwrap();
    if lone.path().ancestors().any(|d| d.join(".oughta").is_dir()) {
        eprintln!("a .oughta/ above the temp dir leaves no place without a project; skipped");
        return;
    }
    let out = oughta(lone.path()).arg("status").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0101"));
}

#[test]
fn dot_oughta_gitignore_nested() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, ".gitignore", "/target\n");
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    assert_eq!(
        read(p, ".gitignore"),
        "/target\n",
        "project's own file untouched"
    );
    let ignore = read(p, ".oughta/.gitignore");
    let lines: Vec<&str> = ignore.lines().collect();
    assert_eq!(lines, ["rigs/*/state/", "run.lock"], "{ignore}");
}

#[test]
fn state_stays_in_the_rig_folder() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/t.yaml", SPEC);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context[int]) -> Verdict:\n    print(\"hello\")\n    ctx.write_store(1)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let before = files(p);
    oughta(p).arg("run").assert().success();
    let after = files(p);
    let mut changed: Vec<&String> = after
        .keys()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    changed.extend(before.keys().filter(|k| !after.contains_key(*k)));
    for path in &changed {
        assert!(
            path.starts_with(".oughta/rigs/x/state/") || *path == ".oughta/run.lock",
            "a run changed {path}"
        );
    }
    for name in ["history.jsonl", "last.json", "last.output", "store.json"] {
        assert!(
            after.contains_key(&format!(".oughta/rigs/x/state/{name}")),
            "{name} missing: {changed:?}"
        );
    }
    assert_eq!(read(p, ".oughta/rigs/x/state/last.output").trim(), "hello");
    assert_eq!(drift_of(p, "x"), "OK");
}
