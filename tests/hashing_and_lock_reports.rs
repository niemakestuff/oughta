//! Spec error wording, links and ignored files in hashing, lock reports, status depth and
//! readings, state times and history selection.

mod common;

use std::path::Path;

use common::{PASSING_RIG, lock, oughta, read, status_json, write};

/// `oughta ARGS` in `p`, returning (exit code, stdout, stderr).
fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The error `oughta status` exits 2 with, for a spec of `files`.
fn spec_error(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    let p = dir.path();
    for (rel, text) in files {
        write(p, rel, text);
    }
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{out}");
    err.trim_end().to_string()
}

/// A project whose oughts are `(name, intent)` keys of `oughts/top.yaml`, in that order, each
/// with a passing rig, locked.
fn locked(oughts: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write_top(p, oughts);
    for (name, _) in oughts {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

fn write_top(p: &Path, oughts: &[(&str, &str)]) {
    let mut text = String::from("intent: Top.\n");
    for (name, intent) in oughts {
        text.push_str(&format!("{name}:\n  intent: {intent}\n  when: always\n"));
    }
    write(p, "oughts/top.yaml", &text);
}

/// Links `link` to the directory `target`: a junction on Windows, a symlink elsewhere.
/// Returns false where the system won't make one.
fn link_dir(target: &Path, link: &Path) -> bool {
    #[cfg(windows)]
    {
        // cmd reads a `/` in a path as a switch.
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .is_ok_and(|o| o.status.success())
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

/// Removes a link made by `link_dir`, not what it points to: a junction is a directory to
/// Windows, a symlink a file to Unix.
fn unlink_dir(link: &Path) {
    if cfg!(windows) {
        std::fs::remove_dir(link).unwrap();
    } else {
        std::fs::remove_file(link).unwrap();
    }
}

fn status_line(p: &Path, name: &str) -> String {
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{err}");
    out.lines()
        .find(|l| l.split_whitespace().nth(2) == Some(name))
        .unwrap_or_else(|| panic!("{out}"))
        .to_string()
}

#[test]
fn e0306_wording() {
    let tail = "has a `when` and children. An ought with `when` is concrete and has no children; remove `when` to make it abstract, or move the children";
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nwhen: always\nb:\n  intent: y\n  when: always\n"
        )]),
        format!("E0306: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  when: always\n  c:\n    intent: z\n    when: always\n"
        )]),
        format!("E0306: oughts/a.yaml:2: ought `b` {tail}")
    );
}

#[test]
fn e0308_wording() {
    let tail = "has no `when` and no children. Add `when` to make it concrete, or add child oughts";
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n")]),
        format!("E0308: oughts/a.yaml: ought `a` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/a.yaml", "intent: x\n\nb:\n  intent: y\n")]),
        format!("E0308: oughts/a.yaml:3: ought `b` {tail}")
    );
}

#[test]
fn e0310_wording() {
    let ought = "intent: x\nwhen: always\n";
    let tail = "is not a valid ought name. Names are lowercase letters, digits and `_`";
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nBad-Key:\n  intent: y\n  when: always\n"
        )]),
        format!("E0310: oughts/a.yaml:2: `Bad-Key` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/Bad.yaml", ought)]),
        format!("E0310: oughts/Bad.yaml: `Bad` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/my dir/a.yaml", ought)]),
        format!("E0310: oughts/my dir/: `my dir` {tail}")
    );
}

#[test]
fn spec_reads_ignored_files() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".gitignore", "oughts/hidden.yaml\n");
    write(p, "oughts/.gitignore", "*.yaml\n");
    write(p, "oughts/hidden.yaml", "intent: x\nwhen: always\n");
    write(p, "oughts/shown.yaml", "intent: y\nwhen: always\n");
    let s = status_json(p);
    assert_eq!(s["hidden"]["drift"], "MISSING", "{s:?}");
    assert_eq!(s["shown"]["drift"], "MISSING", "{s:?}");
}

#[test]
fn directory_link_is_broken() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    std::fs::create_dir_all(p.join("elsewhere")).unwrap();
    if !link_dir(&p.join("elsewhere"), &p.join(".oughta/rigs/one/linked")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    assert_eq!(status_json(p)["one"]["drift"], "BROKEN");
    assert!(
        status_line(p, "one").ends_with("  .oughta/rigs/one/linked is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file"),
        "{}",
        status_line(p, "one")
    );
}

#[test]
fn linked_rig_folder_is_broken() {
    let reason =
        "is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file";
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, "elsewhere/rig/rig.star", PASSING_RIG);
    if !link_dir(&p.join("elsewhere/rig"), &p.join(".oughta/rigs/one")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    assert_eq!(status_json(p)["one"]["drift"], "BROKEN");
    let line = status_line(p, "one");
    assert!(
        line.ends_with(&format!("  .oughta/rigs/one {reason}")),
        "{line}"
    );
    // The same for .oughta/shared/ itself.
    unlink_dir(&p.join(".oughta/rigs/one"));
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(status_json(p)["one"]["drift"], "MISSING");
    std::fs::create_dir_all(p.join("elsewhere/shared")).unwrap();
    let _ = std::fs::remove_dir_all(p.join(".oughta/shared"));
    assert!(link_dir(
        &p.join("elsewhere/shared"),
        &p.join(".oughta/shared")
    ));
    let line = status_line(p, "one");
    assert!(
        line.ends_with(&format!("  .oughta/shared {reason}")),
        "{line}"
    );
}

#[test]
fn ignored_link_skipped() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/one/.gitignore", "linked\n");
    std::fs::create_dir_all(p.join("elsewhere")).unwrap();
    write(p, "elsewhere/data.txt", "outside\n");
    assert_eq!(lock(p, &[]).0, 0);
    if !link_dir(&p.join("elsewhere"), &p.join(".oughta/rigs/one/linked")) {
        eprintln!("directory links unavailable here; skipped");
        return;
    }
    // Neither BROKEN nor MODIFIED: the link isn't in the hashed set.
    assert_eq!(status_json(p)["one"]["drift"], "OK");
    write(p, "elsewhere/data.txt", "changed\n");
    assert_eq!(status_json(p)["one"]["drift"], "OK");
}

#[test]
fn gitignore_patterns_match_case_sensitively() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/one/.gitignore",
        "notes.txt
",
    );
    write(
        p,
        ".oughta/rigs/one/sub/notes.txt",
        "ignored
",
    );
    write(
        p,
        ".oughta/rigs/one/Notes.txt",
        "hashed
",
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        ".oughta/rigs/one/sub/notes.txt",
        "still ignored
",
    );
    assert_eq!(status_json(p)["one"]["drift"], "OK");
    // Even where the file system ignores case, `notes.txt` doesn't match `Notes.txt`.
    write(
        p,
        ".oughta/rigs/one/Notes.txt",
        "changed
",
    );
    assert_eq!(status_json(p)["one"]["drift"], "MODIFIED");
}

#[test]
fn empty_directories_not_hashed() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    for rel in [".oughta/rigs/one/empty", ".oughta/shared/empty/deeper"] {
        std::fs::create_dir_all(p.join(rel)).unwrap();
        assert_eq!(status_json(p)["one"]["drift"], "OK", "{rel}");
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Nothing to lock"), "{out}");
    std::fs::remove_dir_all(p.join(".oughta/rigs/one/empty")).unwrap();
    assert_eq!(status_json(p)["one"]["drift"], "OK");
}

#[test]
fn lock_prose_and_rig_changed() {
    let dir = locked(&[
        ("both", "Both."),
        ("rig_only", "Rig."),
        ("prose_only", "Prose."),
    ]);
    let p = dir.path();
    write_top(
        p,
        &[
            ("both", "Both, edited."),
            ("rig_only", "Rig."),
            ("prose_only", "Prose, edited."),
        ],
    );
    for name in ["both", "rig_only"] {
        write(
            p,
            &format!(".oughta/rigs/{name}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let summary = out.split_once("\n\n").unwrap().1;
    assert_eq!(
        summary,
        "Requirement changes to relay to the human, in plain words:\n  Changed:\n    both: Both, edited. (when: always)\n    prose_only: Prose, edited. (when: always)\nRig changed, intent unchanged: rig_only. Check that each rig still checks its whole intent.\nIntent or when changed, rig unchanged: prose_only\n"
    );
}

#[test]
fn lock_removed_lists_lock_entries() {
    let dir = locked(&[("keep", "Keep."), ("gone", "Gone.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep.")]);
    // `gone` keeps its entry but loses its folder; `stray` is a folder with no entry.
    std::fs::remove_dir_all(p.join(".oughta/rigs/gone")).unwrap();
    write(p, ".oughta/rigs/stray/notes.txt", "x\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "- removed orphan rig folder .oughta/rigs/stray/\n\nRequirement changes to relay to the human, in plain words:\n  Removed:\n    gone\n"
    );
    assert!(!p.join(".oughta/rigs/stray").exists());
    assert!(!read(p, ".oughta/oughta.lock").contains("gone"));
}

#[test]
fn lock_kept_folders_entries_removed() {
    let dir = locked(&[("keep", "Keep."), ("old", "Old.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep."), ("new", "Old.")]);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("! kept orphan rig folder .oughta/rigs/old/: did you rename old to new? rename the rig folder\n"),
        "{out}"
    );
    assert!(
        out.ends_with(
            "Requirement changes to relay to the human, in plain words:\n  Removed:\n    old\n"
        ),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/old/rig.star").is_file());
    assert!(!read(p, ".oughta/oughta.lock").contains("old"));
    let s = status_json(p);
    assert_eq!(s["<orphans>"], serde_json::json!(["old"]));
}

#[test]
fn lock_summary_order() {
    let names = ["zeta", "alpha", "mid", "beta"];
    let dir = locked(&[
        ("zeta", "Z."),
        ("alpha", "A."),
        ("mid", "M."),
        ("beta", "B."),
    ]);
    let p = dir.path();
    // Edit the prose of two, the rigs of two others, and add two.
    let mut spec = String::from("intent: Top.\n");
    for (name, intent) in [
        ("zeta", "Z2."),
        ("alpha", "A2."),
        ("mid", "M."),
        ("beta", "B."),
        ("new_z", "NZ."),
        ("new_a", "NA."),
    ] {
        spec.push_str(&format!("{name}:\n  intent: {intent}\n  when: always\n"));
    }
    write(p, "oughts/top.yaml", &spec);
    // new_z and mid load the rig after them, which lock handles first: spec order still holds.
    let loads = |other: &str| format!("load(\"rig:{other}\", other = \"probe\")\n{PASSING_RIG}");
    write(p, ".oughta/rigs/new_z/rig.star", &loads("new_a"));
    write(p, ".oughta/rigs/new_a/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/mid/rig.star", &loads("beta"));
    write(
        p,
        ".oughta/rigs/beta/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let summary = out.split_once("\n\n").unwrap().1;
    assert_eq!(
        summary,
        "Requirement changes to relay to the human, in plain words:\n  Added:\n    new_z: NZ. (when: always)\n    new_a: NA. (when: always)\n  Changed:\n    zeta: Z2. (when: always)\n    alpha: A2. (when: always)\nRig changed, intent unchanged: mid, beta. Check that each rig still checks its whole intent.\nIntent or when changed, rig unchanged: zeta, alpha\n"
    );
    // Removed: in name order, whatever the spec order was.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nnew_a:\n  intent: NA.\n  when: always\n",
    );
    for name in names {
        std::fs::remove_dir_all(p.join(format!(".oughta/rigs/{name}"))).unwrap();
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with("  Removed:\n    alpha\n    beta\n    mid\n    new_z\n    zeta\n"),
        "{out}"
    );
}

#[test]
fn lock_removing_entries_is_not_nothing() {
    let dir = locked(&[("keep", "Keep."), ("gone", "Gone.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep.")]);
    std::fs::remove_dir_all(p.join(".oughta/rigs/gone")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "Requirement changes to relay to the human, in plain words:\n  Removed:\n    gone\n"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("gone"));
    // Then there's nothing left to do.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "Nothing to lock: the lock already matches.\n\nNo requirement changes.\n"
    );
}

#[test]
fn status_depth_zero_without_targets() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, out, err) = run(p, &["status", "--depth", "0"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "nothing to show\n");
    let (code, out, err) = run(p, &["status", "--depth", "0", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v, serde_json::json!({ "oughts": [], "orphans": [] }));
    write(p, ".oughta/rigs/stray/notes.txt", "x\n");
    let (code, out, err) = run(p, &["status", "--depth", "0"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.trim_end(),
        "! ORPHAN   stray  not a concrete ought in the spec"
    );
    let (_, out, _) = run(p, &["status", "--depth", "0", "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v, serde_json::json!({ "oughts": [], "orphans": ["stray"] }));
}

#[test]
fn drift_reading_counts_once_locked() {
    let dir = common::project();
    let p = dir.path();
    write_top(p, &[("one", "First.")]);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let (code, out, err) = run(p, &["run", "one", "--drift", "MISSING"]);
    assert_eq!(code, 1, "{out}{err}");
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert!(s["one"]["verdict"].is_null(), "{s:?}");
    assert_eq!(s["top"]["verdict"], "UNKNOWN");
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "OK");
    assert_eq!(s["one"]["verdict"], "PASS");
    assert_eq!(s["top"]["verdict"], "PASS");
    // Read again, then the rig changes before the lock: that reading doesn't count.
    let (code, _, _) = run(p, &["run", "one"]);
    assert_eq!(code, 0);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out, err) = run(p, &["run", "one", "--drift", "MODIFIED"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(status_json(p)["one"]["verdict"].is_null());
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited again\n"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "OK");
    assert!(s["one"]["verdict"].is_null(), "{s:?}");
}

#[test]
fn last_json_bad_verdict_or_time() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    let path = ".oughta/rigs/one/state/last.json";
    let good = read(p, path);
    assert_eq!(status_json(p)["one"]["verdict"], "PASS");
    let v: serde_json::Value = serde_json::from_str(&good).unwrap();
    let read_at = v["read_at"].as_str().unwrap();
    for bad in [
        good.replace("\"PASS\"", "\"pass\""),
        good.replace("\"PASS\"", "\"SKIPPED\""),
        good.replace(
            &format!("\"read_at\": \"{read_at}\""),
            "\"read_at\": \"today\"",
        ),
    ] {
        assert_ne!(bad, good);
        write(p, path, &bad);
        assert!(status_json(p)["one"]["verdict"].is_null(), "{bad}");
        let line = status_line(p, "one");
        assert!(
            line.starts_with("· OK ") && line.ends_with(" one  not read yet"),
            "{line}"
        );
    }
}

#[test]
fn state_times_in_utc() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    let last: serde_json::Value =
        serde_json::from_str(&read(p, ".oughta/rigs/one/state/last.json")).unwrap();
    let line = read(p, ".oughta/rigs/one/state/history.jsonl");
    let history: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
    for time in [
        &last["read_at"],
        &last["last_passed_at"],
        &history["read_at"],
    ] {
        let time = time.as_str().unwrap();
        assert!(time.ends_with('Z'), "{time}");
        let t: jiff::Timestamp = time.parse().unwrap();
        assert_eq!(t.to_string(), time);
        // RFC 3339: date, T, time.
        assert_eq!(&time[4..5], "-");
        assert_eq!(&time[10..11], "T");
    }
}

#[test]
fn history_includes_wip_oughts() {
    let dir = locked(&[("one", "First."), ("two", "Second.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First.\n  when: always\n  wip: true\ntwo:\n  intent: Second.\n  when: always\n",
    );
    assert_eq!(status_json(p)["one"]["drift"], "WIP");
    for target in [&["one"][..], &["top"][..], &[][..]] {
        let mut args = vec!["history"];
        args.extend(target);
        let (code, out, err) = run(p, &args);
        assert_eq!(code, 0, "{err}");
        assert!(
            out.lines().any(|l| l.starts_with("✓ PASS     one ")),
            "{target:?}: {out}"
        );
    }
}

#[test]
fn history_json_lists_unread_oughts() {
    let dir = locked(&[("one", "First."), ("two", "Second.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run", "one"]);
    assert_eq!(code, 0);
    let (code, out, err) = run(p, &["history", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let h = v["history"].as_array().unwrap();
    assert_eq!(h.len(), 2, "{v}");
    assert_eq!(h[0]["name"], "one");
    assert_eq!(h[0]["readings"].as_array().unwrap().len(), 1);
    assert_eq!(h[1], serde_json::json!({ "name": "two", "readings": [] }));
    let (code, out, err) = run(p, &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let s = v["stats"].as_array().unwrap();
    assert_eq!(s.len(), 2, "{v}");
    assert_eq!(s[0]["stats"].as_array().unwrap().len(), 1);
    assert_eq!(s[1], serde_json::json!({ "name": "two", "stats": [] }));
}
