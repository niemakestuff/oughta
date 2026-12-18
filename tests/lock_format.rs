//! The lock's format and what `rig_hash` covers (sections 3.2 and 3.3).

mod common;

use std::path::Path;

use common::{PASSING_RIG, drift_of, lock, oughta, read, write};
use sha2::{Digest, Sha256};

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{hex}")
}

/// The value of `field` in the lock entry of `name`.
fn locked(p: &Path, name: &str, field: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("{name} not locked:\n{text}"));
    let line = text[start + 1..]
        .lines()
        .skip(1)
        .take(3)
        .find(|l| l.trim_start().starts_with(&format!("{field}:")))
        .unwrap();
    line.split('"').nth(1).unwrap().to_string()
}

#[test]
fn lock_holds_only_hashes() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: One.\n  when: always\ntwo:\n  intent: Two.\n  when: always\ngroup:\n  intent: Group.\n  three:\n    intent: Three.\n    when: always\n",
    );
    for name in ["one", "two", "three"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let check = |expected: &[&str]| {
        let text = read(p, ".oughta/oughta.lock");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[..2], ["version: 1", "oughts:"], "{text}");
        assert_eq!(lines.len(), 2 + 4 * expected.len(), "{text}");
        for (n, name) in expected.iter().enumerate() {
            let entry = &lines[2 + 4 * n..6 + 4 * n];
            assert_eq!(entry[0], format!("  {name}:"), "{text}");
            for (line, field) in entry[1..]
                .iter()
                .zip(["intent_hash", "when_hash", "rig_hash"])
            {
                let value = line
                    .strip_prefix(&format!("    {field}: \"sha256:"))
                    .and_then(|v| v.strip_suffix('"'))
                    .unwrap_or_else(|| panic!("not a {field}: {line}"));
                assert!(
                    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{line}"
                );
            }
        }
    };
    // Abstract oughts (top, group) have no entry; entries are sorted by name.
    check(&["one", "three", "two"]);
    // A WIP ought gets no entry; one left from before is removed by `oughta lock`.
    write(
        p,
        "oughts/top.yaml",
        &read(p, "oughts/top.yaml").replace("Two.\n", "Two.\n  wip: true\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    check(&["one", "three"]);
    // Nothing else changes the lock: no timestamps, so locking again rewrites nothing.
    let before = read(p, ".oughta/oughta.lock");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    lock(p, &[]);
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}

#[test]
fn prose_hashes_normalized() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: x\none:\n  intent: The first   thing.\n  when: every hour\n";
    write(p, "oughts/top.yaml", spec);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(locked(p, "one", "intent_hash"), sha256(b"The first thing."));
    assert_eq!(locked(p, "one", "when_hash"), sha256(b"every hour"));
    // Reformatting the YAML, or toggling wip off, never makes the ought stale.
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: >\n    The first\n      thing.\n  when: \"  every\\n  hour \"\n  wip: false\n",
    );
    assert_eq!(drift_of(p, "one"), "OK");
    // A changed word does.
    write(p, "oughts/top.yaml", &spec.replace("first", "second"));
    assert_eq!(drift_of(p, "one"), "STALE");
}

/// The hash of these `.oughta/`-relative files, as the lock's `rig_hash` defines it.
fn expected_rig_hash(p: &Path, groups: &[&str]) -> String {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_string_lossy();
                out.push(rel.replace('\\', "/"));
            }
        }
    }
    let base = p.join(".oughta");
    let mut hasher = Sha256::new();
    for group in groups {
        let mut files = Vec::new();
        walk(&base.join(group), &base, &mut files);
        files.sort();
        for rel in files {
            let content = std::fs::read(base.join(&rel)).unwrap();
            hasher.update(rel.as_bytes());
            hasher.update(b"\n");
            hasher.update(content.len().to_string().as_bytes());
            hasher.update(b"\n");
            hasher.update(&content);
        }
    }
    let hex: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

#[test]
fn rig_hash_composition() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: One.\n  when: always\ntwo:\n  intent: Two.\n  when: always\nthree:\n  intent: Three.\n  when: always\nfour:\n  intent: Four.\n  when: always\n",
    );
    write(p, ".oughta/shared/b.star", "B = 1\n");
    write(p, ".oughta/shared/a/x.star", "X = 1\n");
    // one loads two and three; two loads three. four is loaded by nobody.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("load(\"rig:two\", \"TWO\")\nload(\"rig:three\", \"THREE\")\n{PASSING_RIG}"),
    );
    write(p, ".oughta/rigs/one/lib/helper.star", "H = 1\n");
    write(p, ".oughta/rigs/one/fixture.txt", "data\n");
    write(
        p,
        ".oughta/rigs/two/rig.star",
        &format!("load(\"rig:three\", \"THREE\")\nTWO = THREE + 1\n{PASSING_RIG}"),
    );
    write(
        p,
        ".oughta/rigs/three/rig.star",
        &format!("THREE = 3\n{PASSING_RIG}"),
    );
    write(p, ".oughta/rigs/four/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // shared/, then the rig folder, then each loaded rig once, in name order.
    for (name, groups) in [
        ("one", &["shared", "rigs/one", "rigs/three", "rigs/two"][..]),
        ("two", &["shared", "rigs/two", "rigs/three"][..]),
        ("three", &["shared", "rigs/three"][..]),
        ("four", &["shared", "rigs/four"][..]),
    ] {
        assert_eq!(
            locked(p, name, "rig_hash"),
            expected_rig_hash(p, groups),
            "{name}"
        );
    }
    // A change to an indirectly loaded rig reaches the loader; an unrelated rig is untouched.
    write(p, ".oughta/rigs/three/notes.txt", "x\n");
    assert_eq!(drift_of(p, "one"), "MODIFIED");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
    assert_eq!(drift_of(p, "four"), "OK");
}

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
        "intent: t\nx:\n  intent: X.\n  when: always\n",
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

#[test]
fn nothing_outside_oughta_hashed() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, "src/a.rs", "fn a() {}\n");
    assert_eq!(lock(p, &[]).0, 0);
    let before = read(p, ".oughta/oughta.lock");
    // The subject, its native tests, its pins and other oughts aren't in x's rig_hash.
    write(p, "src/a.rs", "fn a() { changed() }\n");
    write(p, "tests/native.rs", "#[test]\nfn t() {}\n");
    write(p, "Cargo.lock", "# pinned\n");
    write(p, "oughts/other.yaml", "intent: Other.\nwhen: always\n");
    assert_eq!(drift_of(p, "x"), "OK");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    oughta(p).args(["run", "x"]).assert().success();
}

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
