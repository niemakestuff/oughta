mod common;

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use std::path::Path;

const CUE_RIG: &str = "def cue(ctx: Context) -> bool:
    return True

def probe(ctx: Context) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";

const SPEC: &str = "intent: top\none:\n  intent: First thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with two concrete oughts, both with rigs, locked.
fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

fn rig_hash(p: &Path, name: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text.find(&format!("  {name}:\n")).unwrap();
    let line = text[start..]
        .lines()
        .find(|l| l.trim_start().starts_with("rig_hash"))
        .unwrap();
    line.split('"').nth(1).unwrap().to_string()
}

#[test]
fn missing_then_ok_after_lock() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        SPEC.replace("when: always\ntwo", "when: hourly\ntwo")
            .as_str(),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert_eq!(s["one"]["rig_exists"], false);
    assert_eq!(s["one"]["needs"], serde_json::json!(["cue", "probe"]));
    assert_eq!(s["two"]["needs"], serde_json::json!(["probe"]));
    write(p, ".oughta/rigs/two/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "one has no rig yet: {out}");
    assert!(out.contains("not locked: one — no rig yet"), "{out}");
    assert!(
        out.contains("Added:") && out.contains("two: Second thing. (when: always)"),
        "{out}"
    );
    assert_eq!(drift_of(p, "two"), "OK");
    assert_eq!(drift_of(p, "one"), "MISSING");
}

#[test]
fn stale_says_what_changed() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing, changed."),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "STALE");
    assert_eq!(s["one"]["needs"], serde_json::json!(["probe"]));
    // Changing when: a rig with a cue, then a new when.
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replacen("when: always", "when: hourly", 1),
    );
    lock(p, &["one"]);
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replacen("when: always", "when: every two hours", 1),
    );
    assert_eq!(status_json(p)["one"]["needs"], serde_json::json!(["cue"]));
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, "oughts/top.yaml", SPEC);
    lock(p, &["one"]);
    // Reformatting the prose changes nothing.
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", ">\n    First\n    thing."),
    );
    assert_eq!(drift_of(p, "one"), "OK");
    // Toggling wip on and off never makes an ought stale.
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: false"),
    );
    assert_eq!(drift_of(p, "one"), "OK");
}

#[test]
fn g12_any_change_changes_the_hash() {
    let dir = locked_project();
    let p = dir.path();
    let check = |p: &Path, expect: &str| {
        assert_eq!(drift_of(p, "one"), expect);
    };
    // Edit.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    check(p, "MODIFIED");
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    check(p, "OK");
    // CRLF hashes the same as LF.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &PASSING_RIG.replace('\n', "\r\n"),
    );
    check(p, "OK");
    // Add, rename, delete a helper.
    write(p, ".oughta/rigs/one/lib/h.star", "X = 1\n");
    check(p, "MODIFIED");
    lock(p, &["one"]);
    check(p, "OK");
    std::fs::rename(
        p.join(".oughta/rigs/one/lib/h.star"),
        p.join(".oughta/rigs/one/lib/g.star"),
    )
    .unwrap();
    check(p, "MODIFIED");
    std::fs::remove_file(p.join(".oughta/rigs/one/lib/g.star")).unwrap();
    check(p, "MODIFIED");
    lock(p, &["one"]);
    // shared/ is in every rig.
    write(p, ".oughta/shared/x.star", "Y = 2\n");
    check(p, "MODIFIED");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
    let (_, out) = lock(p, &[]);
    assert!(
        out.contains("Rig changed, intent unchanged: one, two"),
        "{out}"
    );
    // Ignored files and state never count.
    write(p, ".oughta/rigs/one/.gitignore", "scratch/\n");
    lock(p, &["one"]);
    write(p, ".oughta/rigs/one/scratch/tmp.txt", "x");
    write(p, ".oughta/rigs/one/state/last.json", "{}");
    write(p, ".oughta/shared/scratch.txt", "x");
    write(p, ".gitignore", ".oughta/shared/scratch.txt\n");
    check(p, "OK");
}

#[test]
fn g12_loaded_rig_and_shared_changes_change_the_hash() {
    // one loads a function from two's rig.
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/two/rig.star",
        &format!("def helper() -> int:\n    return 1\n\n{PASSING_RIG}"),
    );
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("load(\"rig:two\", \"helper\")\n\n{PASSING_RIG}"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    let changed = |p: &Path, what: &str| {
        assert_eq!(drift_of(p, "one"), "MODIFIED", "{what}");
        assert_eq!(lock(p, &[]).0, 0, "{what}");
        assert_eq!(drift_of(p, "one"), "OK", "{what}");
    };
    // In the loaded rig's folder: edit, add, rename, delete.
    let two = ".oughta/rigs/two";
    write(
        p,
        &format!("{two}/rig.star"),
        &format!("def helper() -> int:\n    return 2\n\n{PASSING_RIG}"),
    );
    changed(p, "edit in a loaded rig");
    write(p, &format!("{two}/data.txt"), "a\n");
    changed(p, "add in a loaded rig");
    std::fs::rename(p.join(two).join("data.txt"), p.join(two).join("moved.txt")).unwrap();
    changed(p, "rename in a loaded rig");
    std::fs::remove_file(p.join(two).join("moved.txt")).unwrap();
    changed(p, "delete in a loaded rig");
    // In shared/: add, edit, rename, delete.
    write(p, ".oughta/shared/s.star", "S = 1\n");
    changed(p, "add in shared");
    write(p, ".oughta/shared/s.star", "S = 2\n");
    changed(p, "edit in shared");
    std::fs::rename(
        p.join(".oughta/shared/s.star"),
        p.join(".oughta/shared/t.star"),
    )
    .unwrap();
    changed(p, "rename in shared");
    std::fs::remove_file(p.join(".oughta/shared/t.star")).unwrap();
    changed(p, "delete in shared");
}

#[test]
fn g16_hashing_identical_everywhere() {
    let dir = common::project();
    let p = dir.path();
    // A folded intent, with CRLF line endings.
    write(
        p,
        "oughts/g.yaml",
        "intent: x\r\ngolden:\r\n  intent: >\r\n    Golden\r\n    thing.\r\n  when: always\r\n",
    );
    write(p, ".oughta/shared/a/b.star", "B = 1\r\n");
    write(p, ".oughta/rigs/golden/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/golden/lib/z.star", "Z = 'z'\n");
    // Neither counts: an empty folder, and a .gitignore pattern that matches z.star only when
    // matched without regard to case.
    std::fs::create_dir_all(p.join(".oughta/rigs/golden/empty")).unwrap();
    write(p, ".gitignore", ".oughta/rigs/golden/lib/Z.star\n");
    lock(p, &[]);
    assert_eq!(
        rig_hash(p, "golden"),
        "sha256:a9a00ad3025ad97e288f64267ffedf2efe154e053c808de1287fbabc8c6c783c"
    );
    let text = read(p, ".oughta/oughta.lock");
    assert!(
        text.contains("intent_hash: \"sha256:e02d49db68a024f4a4cc6e87abe21256bdc8b560ec788239b9772175d2adca8c\""),
        "{text}"
    );
    assert!(
        text.contains(
            "when_hash: \"sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd\""
        ),
        "{text}"
    );
}

#[test]
fn wip_with_a_lock_entry_until_lock_deactivates_it() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "WIP");
    let human = oughta(p).arg("status").output().unwrap();
    assert!(String::from_utf8_lossy(&human.stdout).contains("still locked: run oughta lock"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated") && out.contains("one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("one:"));
    assert!(p.join(".oughta/rigs/one/rig.star").exists(), "rig kept");
    // Removing wip: MISSING until locked again.
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
}

#[test]
fn orphans_are_removed_by_lock_with_no_targets() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\none:\n  intent: First thing.\n  when: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["<orphans>"], serde_json::json!(["two"]));
    let human = oughta(p).arg("status").output().unwrap();
    assert!(String::from_utf8_lossy(&human.stdout).contains("! ORPHAN   two"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0);
    assert!(
        read(p, ".oughta/oughta.lock").contains("two:"),
        "targets given: orphans stay: {out}"
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Removed:\n    two"), "{out}");
    assert!(!p.join(".oughta/rigs/two").exists());
    assert!(!read(p, ".oughta/oughta.lock").contains("two:"));
}

#[test]
fn forgotten_rig_folder_rename_keeps_history() {
    let dir = locked_project();
    let p = dir.path();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    write(p, ".oughta/rigs/two/state/history.jsonl", "{}\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1);
    assert!(
        out.contains("did you rename two to deux? rename the rig folder"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/state/history.jsonl").exists());
}

#[test]
fn broken_without_rig_star_or_folder() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_file(p.join(".oughta/rigs/one/rig.star")).unwrap();
    assert_eq!(drift_of(p, "one"), "BROKEN");
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 1);
    assert!(out.contains("not locked: one — BROKEN"), "{out}");
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    assert_eq!(drift_of(p, "one"), "BROKEN", "locked, rig folder gone");
    write(p, ".oughta/rigs/two/.gitignore", "rig.star\n");
    assert_eq!(drift_of(p, "two"), "BROKEN", "rig.star ignored");
}

#[test]
fn g11_symlink_in_the_hashed_set_is_broken() {
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/one/rig.star");
    let link = p.join(".oughta/rigs/one/link.star");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link).is_ok();
    // A file symlink needs Developer Mode or admin rights on Windows.
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link).is_ok();
    if made {
        assert_eq!(drift_of(p, "one"), "BROKEN", "file link");
        std::fs::remove_file(&link).unwrap();
        assert_eq!(drift_of(p, "one"), "OK");
    }
    // A directory link (a junction on Windows) needs no extra rights anywhere.
    let elsewhere = tempfile::tempdir().unwrap();
    write(elsewhere.path(), "h.star", "H = 1\n");
    let link = p.join(".oughta").join("rigs").join("two").join("lib");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(elsewhere.path(), &link).is_ok();
    // cmd reads a `/` in a path as a switch.
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.to_string_lossy().replace('/', "\\"))
        .arg(elsewhere.path().to_string_lossy().replace('/', "\\"))
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(made, "couldn't make a directory link");
    assert_eq!(drift_of(p, "two"), "BROKEN", "directory link");
}

#[test]
fn g11_load_outside_the_hashed_set_is_broken() {
    let elsewhere = tempfile::tempdir().unwrap();
    let outside = write(elsewhere.path(), "x.star", "X = 1\n");
    let absolute = outside.to_string_lossy().replace('\\', "/");
    for (path, why) in [
        ("secret.star", "a git-ignored file"),
        ("../x.star", "a path with .."),
        (absolute.as_str(), "an absolute path"),
    ] {
        let dir = locked_project();
        let p = dir.path();
        write(p, ".oughta/rigs/one/secret.star", "X = 1\n");
        write(p, ".oughta/rigs/one/.gitignore", "secret.star\n");
        write(p, ".oughta/rigs/x.star", "X = 1\n");
        lock(p, &["one"]);
        assert_eq!(drift_of(p, "one"), "OK", "{why}");
        write(
            p,
            ".oughta/rigs/one/rig.star",
            &format!("load(\"{path}\", \"X\")\n{PASSING_RIG}"),
        );
        assert_eq!(drift_of(p, "one"), "BROKEN", "{why}");
    }
}

#[test]
fn g14_damaged_lock_refused_old_lock_read() {
    let dir = locked_project();
    let p = dir.path();
    let good = read(p, ".oughta/oughta.lock");
    for (text, code) in [
        (
            format!("<<<<<<< HEAD\n{good}=======\n{good}>>>>>>> other\n"),
            "E0501",
        ),
        ("version: 1\noughts: {}\nextra: true\n".to_string(), "E0502"),
        (good.replacen("sha256:", "sha256:zz", 1), "E0502"),
        ("version: 2\noughts: {}\n".to_string(), "E0503"),
    ] {
        write(p, ".oughta/oughta.lock", &text);
        let out = oughta(p).arg("status").output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with(code));
        let out = oughta(p).args(["init"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "init checks the lock too");
    }
    // Every released lock version stays readable; one older than the current version shows
    // every ought it holds MODIFIED, so an older fixture holds this project's hashes. (Version 1
    // is the only one so far; the rule itself is shown by
    // drift::tests::g14_older_lock_makes_every_ought_modified.)
    let version = |text: &str| -> u32 {
        text.lines().next().unwrap()["version: ".len()..]
            .trim()
            .parse()
            .unwrap()
    };
    let current = version(&good);
    for entry in
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/locks"))
            .unwrap()
    {
        let fixture = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        write(p, ".oughta/oughta.lock", &fixture);
        oughta(p).arg("status").assert().success();
        assert!(version(&fixture) <= current);
        if version(&fixture) < current {
            let s = status_json(p);
            for name in ["one", "two"] {
                if fixture.contains(&format!("\n  {name}:\n")) {
                    assert_eq!(s[name]["drift"], "MODIFIED", "{name}");
                }
            }
        }
    }
}

#[test]
fn g15_locks_merge_cleanly() {
    let dir = locked_project();
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    assert!(before.find("  one:").unwrap() < before.find("  two:").unwrap());
    // Moving oughts around in the spec, or to another file, never rewrites the lock.
    write(
        p,
        "oughts/top.yaml",
        "intent: top\ntwo:\n  intent: Second thing.\n  when: always\n",
    );
    write(
        p,
        "oughts/other/one.yaml",
        "intent: First thing.\nwhen: always\n",
    );
    lock(p, &[]);
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    for line in before.lines().skip(2) {
        assert_eq!(
            line.matches(':').count(),
            if line.contains("sha256") { 2 } else { 1 },
            "{line}"
        );
    }
}

#[test]
fn status_filters_by_drift_and_depth() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/more/deep.yaml",
        "intent: d\nthree:\n  intent: Third.\n  when: always\n",
    );
    let out = oughta(p)
        .args(["status", "--drift", "missing"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("three") && text.contains("more") && !text.contains("one"),
        "{text}"
    );
    let out = oughta(p).args(["status", "--depth", "1"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("top") && text.contains("more") && !text.contains("deep"),
        "{text}"
    );
    let out = oughta(p)
        .args(["status", "more", "--depth", "1", "-v"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("deep") && !text.contains("three") && text.contains("intent: d"),
        "{text}"
    );
    // -v adds a concrete ought's intent and when; without it, neither shows.
    let shows = |args: &[&str]| {
        let out = oughta(p).args(args).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        (
            lines.contains(&"intent: Third.") && lines.contains(&"when: always"),
            text.contains("intent:") || text.contains("when:"),
        )
    };
    assert_eq!(shows(&["status", "three", "-v"]), (true, true));
    assert_eq!(shows(&["status", "three"]), (false, false));
    assert_eq!(shows(&["status", "more"]), (false, false));
}

#[test]
fn g22_abstract_never_looks_better() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/w.yaml",
        "intent: w\nwip: true\nonly:\n  intent: x\n  when: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["w"]["verdict"], "WIP", "only WIP below");
    // Unread oughts count as UNKNOWN, never PASS.
    assert_eq!(s["top"]["verdict"], "UNKNOWN");
}

#[test]
fn g22_worst_descendant_wins_and_pass_needs_all() {
    // Concrete oughts with fixed verdicts, in pairs under abstract oughts.
    let rig = |body: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    {body}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    let verdicts = [
        ("p", "return Verdict.Pass"),
        ("f", "return Verdict.Fail(\"no\")"),
        ("u", "return Verdict.Unknown(\"offline\")"),
        ("e", "fail(\"boom\")"),
    ];
    let pairs = [
        ("fail_unknown", "f", "u", "FAIL"),
        ("error_unknown", "e", "u", "ERROR"),
        ("error_fail", "e", "f", "FAIL"),
        ("all_pass", "p", "p", "PASS"),
        ("one_modified", "p", "p", "UNKNOWN"),
    ];
    let dir = common::project();
    let p = dir.path();
    for (parent, a, b, _) in pairs {
        write(
            p,
            &format!("oughts/{parent}.yaml"),
            &format!(
                "intent: {parent}\n{parent}_a:\n  intent: A.\n  when: always\n{parent}_b:\n  intent: B.\n  when: always\n"
            ),
        );
        for (child, kind) in [("a", a), ("b", b)] {
            let body = verdicts.iter().find(|(k, _)| *k == kind).unwrap().1;
            write(
                p,
                &format!(".oughta/rigs/{parent}_{child}/rig.star"),
                &rig(body),
            );
        }
    }
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").output().unwrap();
    // one_modified_b passed, then its rig changed: its stored PASS no longer counts.
    write(
        p,
        ".oughta/rigs/one_modified_b/rig.star",
        &format!("{}# changed\n", rig("return Verdict.Pass")),
    );
    let s = status_json(p);
    assert_eq!(s["one_modified_b"]["drift"], "MODIFIED");
    for (parent, _, _, expected) in pairs {
        assert_eq!(s[parent]["verdict"], expected, "{parent}");
    }
}
