//! Drift statuses, their precedence, WIP and renames.

mod common;

use std::path::Path;

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use serde_json::{Value, json};

const CUE_RIG: &str = "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

const SPEC: &str = "intent: Top.\none:\n  intent: First thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta status` as text.
fn status_text(p: &Path) -> String {
    let out = oughta(p).arg("status").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The status line of `name`.
fn line_of(text: &str, name: &str) -> String {
    text.lines()
        .find(|l| l.split_whitespace().any(|w| w == name))
        .unwrap_or_else(|| panic!("{name} missing:\n{text}"))
        .to_string()
}

/// `oughta run ARGS --format json`: exit code, rows by name, and stdout of the human form.
fn run(p: &Path, args: &[&str]) -> (i32, serde_json::Map<String, Value>) {
    let out = oughta(p)
        .arg("run")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let v: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("no json: {out:?}"));
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    (out.status.code().unwrap(), rows)
}

fn readings(p: &Path, name: &str) -> usize {
    std::fs::read_to_string(p.join(format!(".oughta/rigs/{name}/state/history.jsonl")))
        .map(|t| t.lines().count())
        .unwrap_or(0)
}

#[test]
fn stale_names_what_changed() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: Top.\none:\n  intent: First thing.\n  when: every hour\n";
    write(p, "oughts/top.yaml", spec);
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    for (from, to, what, needs) in [
        ("First", "Changed", "intent changed", json!(["probe"])),
        ("hour", "day", "when changed", json!(["cue"])),
        (
            "First thing.\n  when: every hour",
            "New.\n  when: every day",
            "intent and when changed",
            json!(["cue", "probe"]),
        ),
    ] {
        write(p, "oughts/top.yaml", &spec.replace(from, to));
        let s = status_json(p);
        assert_eq!(s["one"]["drift"], "STALE");
        assert_eq!(s["one"]["needs"], needs, "{what}");
        let line = line_of(&status_text(p), "one");
        assert!(line.contains(&format!("{what} since lock")), "{line}");
        let out = oughta(p).arg("run").output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(&format!("its {what} since it was locked")),
            "{text}"
        );
    }
}

#[test]
fn modified_accepted_by_lock() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# reviewed\n"),
    );
    assert_eq!(drift_of(p, "one"), "MODIFIED");
    assert!(line_of(&status_text(p), "one").contains("rig changed since lock"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Rig changed, intent unchanged: one"), "{out}");
    assert_eq!(drift_of(p, "one"), "OK");
}

/// What a case shows, the ought's `when`, files in its rig folder, and other project files.
type BrokenCase<'a> = (
    &'a str,
    &'a str,
    Vec<(&'a str, String)>,
    Vec<(&'a str, &'a str)>,
);

#[test]
fn broken_lists_every_invalid_rig() {
    let rig = |prefix: &str| format!("{prefix}{PASSING_RIG}");
    let main_with = |chain: &str| {
        format!(
            "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return {chain}\n"
        )
    };
    let probe_with = |params: &str| {
        format!(
            "def probe(ctx: Context{params}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    let drill_with = |cases: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef judge(param: int) -> Verdict:\n    return Verdict.Pass if param < 10 else Verdict.Fail(\"big\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(judge, cases = {cases})\n"
        )
    };
    // (what, when, files in the rig folder, other files) for an ought `x` in `oughts/t.yaml`.
    let cases: Vec<BrokenCase> = vec![
        ("parse error", "always", vec![("rig.star", "def probe(:\n".into())], vec![]),
        ("type error", "always", vec![("rig.star", rig("X: int = \"a\"\n"))], vec![]),
        ("no main()", "always", vec![("rig.star", "X = 1\n".into())], vec![]),
        (
            "main() returns no Rig",
            "always",
            vec![("rig.star", "def main() -> int:\n    return 1\n".into())],
            vec![],
        ),
        ("no probe", "hourly", vec![("rig.star", main_with("Rig().cue(cue)"))], vec![]),
        ("a method twice", "hourly", vec![("rig.star", main_with("Rig().cue(cue).cue(cue).probe(probe)"))], vec![]),
        ("a cue for always", "always", vec![("rig.star", main_with("Rig().cue(cue).probe(probe)"))], vec![]),
        ("no cue for prose", "hourly", vec![("rig.star", main_with("Rig().probe(probe)"))], vec![]),
        ("a bad parameter name", "always", vec![("rig.star", probe_with(", foo: str"))], vec![]),
        ("an injected parameter not str", "always", vec![("rig.star", probe_with(", HOME: int = 0"))], vec![]),
        ("drill cases that can't fail", "always", vec![("rig.star", drill_with("[(1, Verdict.Pass)]"))], vec![]),
        ("a mistyped drill case", "always", vec![("rig.star", drill_with("[(1, Verdict.Pass), (\"a\", Verdict.Fail)]"))], vec![]),
        (
            "mismatched store types",
            "hourly",
            vec![(
                "rig.star",
                "def cue(ctx: Context[int]) -> bool:\n    return True\n\ndef probe(ctx: Context[str]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n".into(),
            )],
            vec![],
        ),
        (
            "a load loop",
            "always",
            vec![
                ("rig.star", rig("load(\"a.star\", \"A\")\n")),
                ("a.star", "load(\"b.star\", \"B\")\nA = 1\n".into()),
                ("b.star", "load(\"a.star\", \"A\")\nB = 1\n".into()),
            ],
            vec![],
        ),
        (
            "a load with ..",
            "always",
            vec![("rig.star", rig("load(\"../y/h.star\", \"H\")\n"))],
            vec![(".oughta/rigs/y/h.star", "H = 1\n")],
        ),
        (
            "a load of an ignored file",
            "always",
            vec![
                ("rig.star", rig("load(\"h.star\", \"H\")\n")),
                ("h.star", "H = 1\n".into()),
                (".gitignore", "h.star\n".into()),
            ],
            vec![],
        ),
        (
            "a load of an abstract ought",
            "always",
            vec![("rig.star", rig("load(\"rig:t\", \"H\")\n"))],
            vec![],
        ),
        (
            "rig.star matched by a .gitignore",
            "always",
            vec![("rig.star", PASSING_RIG.into()), (".gitignore", "rig.star\n".into())],
            vec![],
        ),
        ("no rig.star", "always", vec![("helper.star", "H = 1\n".into())], vec![]),
    ];
    // The reason each case shows in `oughta status`.
    let reasons = [
        ("parse error", "Parse error"),
        ("type error", "does not match the type annotation"),
        ("no main()", "has no main()"),
        ("main() returns no Rig", "main() must return a Rig"),
        ("no probe", "the rig has no probe"),
        ("a method twice", "Rig.cue is called twice"),
        (
            "a cue for always",
            "the rig has a cue, but its ought's when is `always`",
        ),
        ("no cue for prose", "the rig has no cue"),
        ("a bad parameter name", "parameter `foo`"),
        ("an injected parameter not str", "must be typed str"),
        (
            "drill cases that can't fail",
            "at least one case expecting Verdict.Pass and one",
        ),
        ("a mistyped drill case", "doesn't match param's type"),
        ("mismatched store types", "different store types"),
        ("a load loop", "load loop"),
        ("a load with ..", "without `..` or absolute paths"),
        ("a load of an ignored file", "outside the hashed set"),
        ("a load of an abstract ought", "is not a concrete ought"),
        (
            "rig.star matched by a .gitignore",
            "rig.star is matched by a .gitignore",
        ),
        ("no rig.star", "rig.star is missing"),
    ];
    for (what, when, rig_files, others) in cases {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            &format!("intent: t\nx:\n  intent: X.\n  when: {when}\n"),
        );
        for (name, text) in &rig_files {
            write(p, &format!(".oughta/rigs/x/{name}"), text);
        }
        for (path, text) in &others {
            write(p, path, text);
        }
        let s = status_json(p);
        assert_eq!(s["x"]["drift"], "BROKEN", "{what}: {}", s["x"]);
        let line = line_of(&status_text(p), "x");
        let why = reasons
            .iter()
            .find(|(w, _)| *w == what)
            .map(|(_, r)| *r)
            .unwrap();
        assert!(line.contains(why), "{what}: {line}");
        let (code, out) = lock(p, &["x"]);
        assert_eq!(code, 1, "{what}: {out}");
        assert!(out.contains("not locked: x — BROKEN"), "{what}: {out}");
    }
    // Locked, then its rig folder disappears; and a symlink in the hashed set. Symlinks need
    // Developer Mode or admin rights on Windows: without them this test can't check that case.
    let refused = |p: &Path, name: &str, why: &str| {
        assert_eq!(drift_of(p, name), "BROKEN");
        let line = line_of(&status_text(p), name);
        assert!(line.contains(why), "{line}");
        let (code, out) = lock(p, &[name]);
        assert_eq!(code, 1, "{out}");
        assert!(
            out.contains(&format!("not locked: {name} — BROKEN")),
            "{out}"
        );
    };
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    refused(p, "one", "its rig folder .oughta/rigs/one/ is missing");
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/two/rig.star");
    let link = p.join(".oughta/rigs/two/link.star");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link);
    if let Err(e) = made {
        panic!("can't make a symlink here, so the symlink case isn't checked: {e}");
    }
    refused(p, "two", ".oughta/rigs/two/link.star is a symlink");
}

#[test]
fn orphans_removed_by_full_lock() {
    let dir = locked_project();
    let p = dir.path();
    // `two` leaves the spec (lock entry and folder), a stray folder has a file and a state/,
    // and a folder is named after an abstract ought.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    write(p, ".oughta/rigs/stray/notes.txt", "stray\n");
    write(p, ".oughta/rigs/stray/state/history.jsonl", "{}\n");
    write(p, ".oughta/rigs/top/rig.star", PASSING_RIG);
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!(["stray", "top", "two"]));
    let text = status_text(p);
    for name in ["stray", "top", "two"] {
        assert!(
            text.lines()
                .any(|l| l.contains("ORPHAN") && l.split_whitespace().any(|w| w == name)),
            "{name}: {text}"
        );
    }
    // Locking named oughts leaves orphans alone.
    assert_eq!(lock(p, &["one"]).0, 0);
    assert!(read(p, ".oughta/oughta.lock").contains("  two:"));
    assert!(p.join(".oughta/rigs/stray").is_dir());
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!read(p, ".oughta/oughta.lock").contains("  two:"));
    for name in ["stray", "top", "two"] {
        assert!(
            !p.join(".oughta/rigs").join(name).exists(),
            "{name} kept: {out}"
        );
    }
    assert_eq!(status_json(p)["<orphans>"], json!([]));
    // A renamed WIP ought isn't MISSING, so nothing keeps its old folder: the lock deletes it.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\n  wip: true\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/one/"),
        "{out}"
    );
    assert!(!p.join(".oughta/rigs/one").exists());
}

#[test]
fn state_left_behind_is_no_rig_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    // A commit renames one to uno, with its folder, and deletes two; a teammate's pull removes
    // the tracked files and leaves each git-ignored state/ behind. An empty folder isn't tracked
    // either.
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/uno")).unwrap();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\n",
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(p, ".oughta/rigs/one/state/history.jsonl", "{}\n");
    write(p, ".oughta/rigs/two/state/history.jsonl", "{}\n");
    std::fs::create_dir_all(p.join(".oughta/rigs/empty")).unwrap();
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!([]));
    let text = status_text(p);
    assert!(!text.contains("ORPHAN"), "{text}");
    oughta(p).arg("run").assert().success();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("orphan"), "{out}");
    // An ought with only state/ is MISSING with no rig, or BROKEN for its missing folder once
    // locked, as on a fresh clone.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nuno:\n  intent: First thing.\n  when: always\none:\n  intent: Again.\n  when: always\n",
    );
    std::fs::remove_file(p.join(".oughta/rigs/uno/rig.star")).unwrap();
    let s = status_json(p);
    assert_eq!(s["one"]["drift"], "MISSING");
    assert_eq!(s["one"]["rig_exists"], false);
    assert_eq!(s["uno"]["drift"], "BROKEN");
    let line = line_of(&status_text(p), "uno");
    assert!(
        line.contains("it's locked, but its rig folder .oughta/rigs/uno/ is missing"),
        "{line}"
    );
    let (code, rows) = run(p, &[]);
    assert_eq!(code, 1);
    assert!(
        rows["one"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("it has no rig yet")),
        "{}",
        rows["one"]
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: one — no rig yet"), "{out}");
}

#[test]
fn abstract_oughts_have_no_drift() {
    let dir = locked_project();
    let p = dir.path();
    let s = status_json(p);
    assert_eq!(s["top"]["kind"], "abstract");
    assert!(s["top"].get("drift").is_none(), "{}", s["top"]);
    assert_eq!(s["one"]["drift"], "OK");
    // Even a folder named after it is no rig: the abstract ought stays without drift.
    let filtered = oughta(p)
        .args(["status", "--drift", "OK", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&filtered.stdout).unwrap();
    for e in v["oughts"].as_array().unwrap() {
        assert_eq!(e["kind"] == "abstract", e.get("drift").is_none(), "{e}");
    }
}

#[test]
fn drift_precedence() {
    // STALE beats MODIFIED: a hand-edited rig on a stale ought shows as STALE.
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    write(p, "oughts/top.yaml", &SPEC.replace("First", "Changed"));
    assert_eq!(drift_of(p, "one"), "STALE");
    // MISSING beats STALE and MODIFIED: an ought with no lock entry is MISSING.
    write(p, "oughts/top.yaml", &SPEC.replace("one:", "three:"));
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/three")).unwrap();
    assert_eq!(drift_of(p, "three"), "MISSING");
    // BROKEN beats MISSING and STALE.
    write(p, ".oughta/rigs/three/rig.star", "def probe(:\n");
    assert_eq!(drift_of(p, "three"), "BROKEN");
    write(p, ".oughta/rigs/two/rig.star", "def probe(:\n");
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("one:", "three:").replace("Second", "Other"),
    );
    assert_eq!(drift_of(p, "two"), "BROKEN");
    // WIP beats everything.
    write(
        p,
        "oughts/top.yaml",
        &SPEC
            .replace("one:", "three:")
            .replace("Second thing.", "Other.\n  wip: true"),
    );
    assert_eq!(drift_of(p, "two"), "WIP");
}

#[test]
fn wip_reaches_down() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/shop.yaml",
        "intent: Shop.\nbilling:\n  intent: Billing.\n  wip: true\n  refunds:\n    intent: Refunds.\n    deep:\n      intent: Deep.\n      when: always\n  export:\n    intent: Export.\n    when: always\nsearch:\n  intent: Search.\n  when: always\n  wip: true\nlive:\n  intent: Live.\n  when: always\n",
    );
    let s = status_json(p);
    for name in ["deep", "export", "search"] {
        assert_eq!(s[name]["drift"], "WIP", "{name}");
    }
    assert_eq!(s["live"]["drift"], "MISSING");
    assert_eq!(s["billing"]["verdict"], "WIP");
    let text = status_text(p);
    assert!(
        line_of(&text, "deep").contains("WIP") && line_of(&text, "deep").contains("(via billing)")
    );
    assert!(line_of(&text, "export").contains("(via billing)"));
    let search = line_of(&text, "search");
    assert!(
        search.contains("WIP") && !search.contains("via"),
        "{search}"
    );
    // Still locked: status says so.
    write(p, ".oughta/rigs/live/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/shop.yaml",
        &read(p, "oughts/shop.yaml").replace("Live.\n", "Live.\n  wip: true\n"),
    );
    let live = line_of(&status_text(p), "live");
    assert!(
        live.contains("WIP") && live.contains("(still locked: run oughta lock)"),
        "{live}"
    );
}

#[test]
fn wip_never_read() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n  wip: true\nok:\n  intent: Ok.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/ok/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    let s = status_json(p);
    assert_eq!(s["x"]["drift"], "WIP");
    assert!(s["x"].get("needs").is_none(), "WIP oughts get no needs");
    for args in [
        &[][..],
        &["--skip-cue"][..],
        &["--skip-cue", "--drift", "MISSING,STALE,MODIFIED"][..],
    ] {
        let (code, rows) = run(p, args);
        assert_eq!(code, 0, "{args:?}");
        assert!(!rows.contains_key("x"), "{args:?}: {rows:?}");
    }
    // Naming it reports its WIP status instead of reading it.
    let (code, rows) = run(p, &["x", "--skip-cue", "--drift", "MISSING"]);
    assert_eq!(code, 1);
    assert_eq!(rows["x"]["drift"], "WIP");
    assert_eq!(rows["x"]["result"], "not_run");
    let out = oughta(p).args(["run", "--drift", "WIP"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0106"));
    oughta(p).args(["drill", "x"]).assert().code(1);
    assert_eq!(readings(p, "x"), 0, "never read");
    assert_eq!(readings(p, "ok"), 3);
}

#[test]
fn wip_still_locked_counts_until_deactivated() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing.\n  wip: true"),
    );
    // Still locked: not read, and it counts as not passing.
    let (code, rows) = run(p, &[]);
    assert_eq!(code, 1);
    assert_eq!(rows["one"]["drift"], "WIP");
    assert_eq!(rows["one"]["code"], "E0202");
    assert_eq!(readings(p, "one"), 1);
    // `oughta lock` removes the entry and tells the human it's deactivated.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("Deactivated (marked WIP, no longer checked):\n    one: First thing."),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("  one:"));
    assert_eq!(run(p, &[]).0, 0, "no longer counts");
    // Rig and state are kept; removing wip makes it MISSING until locked again.
    assert!(p.join(".oughta/rigs/one/rig.star").is_file());
    assert_eq!(readings(p, "one"), 1);
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(drift_of(p, "one"), "MISSING");
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "one"), "OK");
}

#[test]
fn rename_with_folder_keeps_history() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    std::fs::rename(p.join(".oughta/rigs/two"), p.join(".oughta/rigs/deux")).unwrap();
    let s = status_json(p);
    assert_eq!(s["deux"]["drift"], "MISSING");
    assert_eq!(s["<orphans>"], json!(["two"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("deux: Second thing.") && out.contains("Removed:\n    two"),
        "{out}"
    );
    let text = read(p, ".oughta/oughta.lock");
    assert!(
        text.contains("  deux:") && !text.contains("  two:"),
        "{text}"
    );
    assert_eq!(readings(p, "deux"), 1, "history moved with the folder");
    oughta(p).arg("run").assert().success();
    assert_eq!(readings(p, "deux"), 2);
}

#[test]
fn forgotten_rename_keeps_the_orphan_folder() {
    let dir = locked_project();
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    write(p, "oughts/top.yaml", &SPEC.replace("two:", "deux:"));
    let s = status_json(p);
    assert_eq!(s["deux"]["drift"], "MISSING");
    assert_eq!(s["deux"]["rig_exists"], false);
    assert_eq!(s["<orphans>"], json!(["two"]));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("did you rename two to deux? rename the rig folder"),
        "{out}"
    );
    assert_eq!(readings(p, "two"), 1, "history kept");
    // Once the folder is renamed, the lock goes through.
    std::fs::rename(p.join(".oughta/rigs/two"), p.join(".oughta/rigs/deux")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(readings(p, "deux"), 1);
}

#[test]
fn only_ok_read_by_default() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nok:\n  intent: Ok.\n  when: always\nmiss:\n  intent: Miss.\n  when: always\nstale:\n  intent: Stale.\n  when: always\nmodified:\n  intent: Modified.\n  when: always\n";
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("miss:\n  intent: Miss.\n  when: always\n", ""),
    );
    for name in ["ok", "stale", "modified"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("Stale.", "Stale, changed."),
    );
    write(p, ".oughta/rigs/miss/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/modified/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    for (name, drift) in [
        ("miss", "MISSING"),
        ("stale", "STALE"),
        ("modified", "MODIFIED"),
    ] {
        assert!(line_of(&text, name).contains(drift), "{text}");
        assert!(
            text.contains(&format!(
                "To run it anyway: oughta run {name} --skip-cue --drift {drift}"
            )),
            "{text}"
        );
        assert_eq!(readings(p, name), 0, "{name} read");
    }
    assert_eq!(readings(p, "ok"), 1);
    // --drift adds statuses to what's read.
    let (code, rows) = run(p, &["--drift", "MODIFIED,MISSING"]);
    assert_eq!(code, 1, "drifted oughts never count as passing");
    assert_eq!(rows["modified"]["verdict"], "PASS");
    assert_eq!(rows["miss"]["verdict"], "PASS");
    assert_eq!(rows["stale"]["result"], "not_run");
    assert_eq!(readings(p, "stale"), 0);
    let (code, rows) = run(p, &["--drift", "STALE"]);
    assert_eq!(code, 1, "drifted oughts never count as passing");
    assert_eq!(rows["stale"]["verdict"], "PASS");
    assert_eq!(readings(p, "stale"), 1);
    assert_eq!(rows["modified"]["result"], "not_run");
}

#[test]
fn miscased_rig_folder_is_broken() {
    let dir = locked_project();
    let p = dir.path();
    // A folder named in another case: the same folder on Windows and macOS, another on Linux.
    std::fs::rename(p.join(".oughta/rigs/one"), p.join(".oughta/rigs/One")).unwrap();
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third thing.\n  when: always\n"),
    );
    write(p, ".oughta/rigs/THREE/rig.star", PASSING_RIG);
    let s = status_json(p);
    assert_eq!(s["<orphans>"], json!([]));
    for (name, folder) in [("one", "One"), ("three", "THREE")] {
        assert_eq!(s[name]["drift"], "BROKEN", "{name}");
        assert_eq!(s[name]["rig_exists"], true, "{name}");
        let line = line_of(&status_text(p), name);
        assert!(
            line.contains(&format!(
                "its rig folder is .oughta/rigs/{folder}/: rename it to .oughta/rigs/{name}/"
            )),
            "{line}"
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(p.join(".oughta/rigs/One/rig.star").is_file(), "{out}");
    assert!(p.join(".oughta/rigs/THREE/rig.star").is_file(), "{out}");
    assert!(!out.contains("removed"), "{out}");
    // Renamed back, all is well again.
    std::fs::rename(p.join(".oughta/rigs/One"), p.join(".oughta/rigs/one")).unwrap();
    assert_eq!(drift_of(p, "one"), "OK");
}
