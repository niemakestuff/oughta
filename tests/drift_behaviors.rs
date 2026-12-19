//! Drift messages, `status` details, `oughta lock` output, `history` output and state files.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{PASSING_RIG, drift_of, lock, oughta, read, sleep_cmd, status_json, write};
use serde_json::{Value, json};

const SPEC: &str = "intent: Top.\none:\n  intent: First thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

const CUE_RIG: &str = "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

/// `SPEC` with `one` looked at hourly.
fn hourly_spec() -> String {
    SPEC.replacen("when: always", "when: hourly", 1)
}

/// The three ways `one` of `hourly_spec()` can go STALE, with what changed.
fn stale_specs() -> [(String, &'static str); 3] {
    let intent = hourly_spec().replace("First thing.", "First thing, changed.");
    [
        (intent.clone(), "intent"),
        (
            hourly_spec().replace("when: hourly", "when: every two hours"),
            "when",
        ),
        (
            intent.replace("when: hourly", "when: every two hours"),
            "intent and when",
        ),
    ]
}

/// `hourly_spec()` with a cue rig for `one`, locked.
fn hourly_project() -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", &hourly_spec());
    write(p, ".oughta/rigs/one/rig.star", CUE_RIG);
    write(p, ".oughta/rigs/two/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// A project with one ought `x` (`when: always`) whose rig is `rig`, not locked.
fn project_x(rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    write(
        dir.path(),
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(dir.path(), ".oughta/rigs/x/rig.star", rig);
    dir
}

/// `oughta ARGS`: exit code, stdout and stderr.
fn cmd(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// `oughta run ARGS --format json`: the rows by name.
fn run_rows(p: &Path, args: &[&str]) -> serde_json::Map<String, Value> {
    let (_, out, err) = cmd(p, &[&["run"], args, &["--format", "json"]].concat());
    let v: Value = serde_json::from_str(&out).unwrap_or_else(|_| panic!("no json: {out}{err}"));
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    rows
}

/// `oughta run` as text.
fn run_text(p: &Path) -> String {
    cmd(p, &["run"]).1
}

/// The `oughta status` line of `name`.
fn status_line(p: &Path, args: &[&str], name: &str) -> String {
    let (code, out, err) = cmd(p, &[&["status"], args].concat());
    assert_eq!(code, 0, "{err}");
    out.lines()
        .find(|l| l.split_whitespace().any(|w| w == name))
        .unwrap_or_else(|| panic!("{name} missing:\n{out}"))
        .trim_end()
        .to_string()
}

fn spec_with(from: &str, to: &str) -> String {
    let s = SPEC.replacen(from, to, 1);
    assert_ne!(s, SPEC, "{from} not in the spec");
    s
}

/// A rig whose real probe and drill probe share `judge`; `cases` as Starlark.
fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: Context) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

/// A rig whose drill probe runs `command` (a Starlark list); case 1 passes, case 2 fails.
fn drill_command_rig(command: &str) -> String {
    format!(
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    ctx.run_command({command})\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"two\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    )
}

// Drift messages.

#[test]
fn e0201_missing_says_whether_a_rig_exists() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    let text = run_text(p);
    assert!(
        text.contains("E0201: one is MISSING: it has no rig yet. Build .oughta/rigs/one/rig.star, then run: oughta lock one"),
        "{text}"
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let text = run_text(p);
    assert!(
        text.contains("E0201: one is MISSING: its rig isn't locked yet. Check it with its drill cases, then run: oughta lock one"),
        "{text}"
    );
    assert!(
        text.contains("To run it anyway: oughta run one --skip-cue --drift MISSING"),
        "{text}"
    );
}

#[test]
fn broken_reason_for_a_missing_rig_folder() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with("  it's locked, but its rig folder .oughta/rigs/one/ is missing"),
        "{line}"
    );
}

#[test]
fn e0202_wip_still_locked_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing.\n  wip: true"),
    );
    let text = run_text(p);
    assert!(
        text.contains(
            "E0202: one is WIP but still locked, so it counts as not passing. Run: oughta lock one"
        ),
        "{text}"
    );
    assert_eq!(lock(p, &["one"]).0, 0);
    let text = run_text(p);
    assert!(!text.contains("E0202"), "{text}");
    assert!(run_rows(p, &["one"])["one"].get("code").is_none());
}

#[test]
fn e0203_stale_says_what_to_rebuild() {
    let dir = hourly_project();
    let p = dir.path();
    for ((spec, what), rebuild) in
        stale_specs()
            .into_iter()
            .zip(["the probe", "the cue", "the probe and the cue"])
    {
        write(p, "oughts/top.yaml", &spec);
        let text = run_text(p);
        let want = format!(
            "E0203: one is STALE: its {what} changed since it was locked. Rebuild {rebuild}, then run: oughta lock one"
        );
        assert!(text.contains(&want), "{want}\n{text}");
    }
}

#[test]
fn e0204_modified_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let text = run_text(p);
    assert!(
        text.contains("E0204: one is MODIFIED: its rig changed since it was locked. Review the change, then run: oughta lock one"),
        "{text}"
    );
}

#[test]
fn e0205_broken_message_gives_the_reason() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    let text = run_text(p);
    assert!(
        text.contains("E0205: one is BROKEN: it's locked, but its rig folder .oughta/rigs/one/ is missing. Fix .oughta/rigs/one/, then run: oughta lock one"),
        "{text}"
    );
}

#[test]
fn e0206_orphan_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    let text = run_text(p);
    assert!(
        text.contains("E0206: two is an ORPHAN: it has a lock entry or rig folder but isn't a concrete ought. Run: oughta lock"),
        "{text}"
    );
}

#[test]
fn drift_codes_in_run_json() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing, changed."),
    );
    let rows = run_rows(p, &[]);
    let one = &rows["one"];
    assert_eq!(one["result"], "not_run");
    assert_eq!(one["code"], "E0203");
    assert_eq!(
        one["message"],
        "one is STALE: its intent changed since it was locked. Rebuild the probe, then run: oughta lock one"
    );
    assert!(rows["two"].get("code").is_none(), "{rows:?}");
}

// What `status` says.

#[test]
fn status_drift_details() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    assert!(status_line(p, &[], "one").ends_with("  not locked yet"));
    let dir = hourly_project();
    let p = dir.path();
    for (spec, what) in stale_specs() {
        write(p, "oughts/top.yaml", &spec);
        let line = status_line(p, &[], "one");
        assert!(line.starts_with("! STALE"), "{line}");
        assert!(
            line.ends_with(&format!("  {what} changed since lock")),
            "{line}"
        );
    }
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    assert!(status_line(p, &[], "one").ends_with("  rig changed since lock"));
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    assert!(
        status_line(p, &[], "one")
            .ends_with("  it's locked, but its rig folder .oughta/rigs/one/ is missing")
    );
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    let line = status_line(p, &[], "two");
    assert!(line.starts_with("! ORPHAN"), "{line}");
    assert!(
        line.ends_with("  not a concrete ought in the spec"),
        "{line}"
    );
}

#[test]
fn status_wip_details() {
    let dir = locked_project();
    let p = dir.path();
    let flagged_self = spec_with("First thing.", "First thing.\n  wip: true");
    let flagged_top = spec_with("intent: Top.", "intent: Top.\nwip: true");
    write(p, "oughts/top.yaml", &flagged_top);
    assert!(
        status_line(p, &[], "one").ends_with("  (via top; still locked: run oughta lock)"),
        "{}",
        status_line(p, &[], "one")
    );
    write(p, "oughts/top.yaml", &flagged_self);
    assert!(status_line(p, &[], "one").ends_with("  (still locked: run oughta lock)"));
    assert_eq!(lock(p, &["one"]).0, 0);
    let line = status_line(p, &[], "one");
    assert!(
        line.starts_with("- WIP") && line.ends_with(" one"),
        "{line}"
    );
    write(p, "oughts/top.yaml", &flagged_top);
    assert_eq!(lock(p, &[]).0, 0);
    assert!(status_line(p, &[], "one").ends_with("  (via top)"));
}

#[test]
fn broken_reason_for_a_symlink() {
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/one/rig.star");
    let link = p.join(".oughta/rigs/one/link.star");
    // Symlinks need Developer Mode or admin rights on Windows: without them this test can't
    // check anything, so it fails rather than pass unseen.
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link);
    if let Err(e) = made {
        panic!("can't make a symlink here, so nothing is checked: {e}");
    }
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with("  .oughta/rigs/one/link.star is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file"),
        "{line}"
    );
}

#[test]
fn status_unread_ok_ought() {
    let dir = locked_project();
    let p = dir.path();
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("· OK"), "{line}");
    assert!(line.ends_with(" one  not read yet"), "{line}");
}

#[test]
fn status_nothing_to_show() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out, _) = cmd(p, &["status", "--drift", "BROKEN"]);
    assert_eq!(code, 0);
    assert_eq!(out, "nothing to show\n");
}

#[test]
fn status_orphans_need_no_targets() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    let shows = |args: &[&str]| {
        let (code, out, _) = cmd(p, &[&["status"], args].concat());
        assert_eq!(code, 0);
        let (_, j, _) = cmd(p, &[&["status"], args, &["--format", "json"]].concat());
        let j: Value = serde_json::from_str(&j).unwrap();
        let human = out.contains("! ORPHAN");
        let in_json = j["orphans"] == json!(["two"]);
        assert_eq!(human, in_json, "{out}\n{j}");
        human
    };
    assert!(shows(&[]));
    assert!(shows(&["--drift", "ORPHAN"]));
    assert!(shows(&["--drift", "MISSING,ORPHAN"]));
    assert!(!shows(&["--drift", "MISSING"]));
    assert!(!shows(&["one"]));
    assert!(!shows(&["top", "--drift", "ORPHAN"]));
}

#[test]
fn orphans_sorted_and_found_by_folder() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    write(p, ".oughta/rigs/zeta/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/alpha/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/top/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/notes.txt", "not a rig folder\n");
    // `two` is an orphan by its lock entry alone.
    std::fs::remove_dir_all(p.join(".oughta/rigs/two")).unwrap();
    assert_eq!(
        status_json(p)["<orphans>"],
        json!(["alpha", "top", "two", "zeta"])
    );
}

#[test]
fn status_depth_from_the_root() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/other.yaml",
        "intent: Other.\ngroup:\n  intent: Group.\n  three:\n    intent: Third.\n    when: always\n",
    );
    let names = |args: &[&str]| -> Vec<String> {
        let (code, out, err) = cmd(p, &[&["status", "--format", "json"], args].concat());
        assert_eq!(code, 0, "{err}");
        let v: Value = serde_json::from_str(&out).unwrap();
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(names(&["--depth", "1"]), ["other", "top"]);
    assert_eq!(
        names(&["--depth", "2"]),
        ["other", "group", "top", "one", "two"]
    );
    assert_eq!(names(&["top", "--depth", "0"]), ["top"]);
    assert_eq!(names(&["other", "--depth", "1"]), ["other", "group"]);
}

#[test]
fn status_verbose_prose_normalized() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", ">\n    First\n      thing.").replacen(
            "when: always",
            "when: >\n    always",
            1,
        ),
    );
    write(
        p,
        "oughts/dir/inner.yaml",
        "intent: Inner.\nthree:\n  intent: Third.\n  when: always\n",
    );
    let (code, out, err) = cmd(p, &["status", "-v"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().collect();
    let at = |name: &str| {
        lines
            .iter()
            .position(|l| l.split_whitespace().nth(2) == Some(name))
            .unwrap_or_else(|| panic!("{name}:\n{out}"))
    };
    let one = at("one");
    assert_eq!(lines[one + 1].trim(), "intent: First thing.", "{out}");
    assert_eq!(lines[one + 2].trim(), "when: always", "{out}");
    let d = at("dir");
    assert!(!lines[d + 1].trim().starts_with("intent:"), "{out}");
    assert_eq!(lines[at("inner") + 1].trim(), "intent: Inner.", "{out}");
}

#[test]
fn derived_verdict_wip_when_nothing_counts() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n  wip: true\n",
    );
    let s = status_json(p);
    assert_eq!(s["top"]["verdict"], "WIP");
    let line = status_line(p, &[], "top");
    assert!(line.starts_with("- WIP"), "{line}");
}

/// Every file under `root` with its bytes and modification time.
fn snapshot(root: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    let mut all = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let meta = std::fs::metadata(&path).unwrap();
                all.push((
                    path.display().to_string(),
                    std::fs::read(&path).unwrap(),
                    meta.modified().unwrap(),
                ));
            }
        }
    }
    all.sort();
    all
}

#[test]
fn status_and_history_change_no_files() {
    let dir = locked_project();
    let p = dir.path();
    assert_eq!(cmd(p, &["run"]).0, 0);
    std::fs::remove_file(p.join(".oughta/run.lock")).unwrap();
    let before = snapshot(p);
    std::thread::sleep(Duration::from_millis(50));
    for args in [
        &["status"][..],
        &["status", "-v"],
        &["status", "--format", "json"],
        &["history"],
        &["history", "--stats"],
        &["history", "--format", "json"],
    ] {
        assert_eq!(cmd(p, args).0, 0, "{args:?}");
    }
    assert!(snapshot(p) == before, "a file changed");
    assert!(!p.join(".oughta/run.lock").exists());
}

// What `oughta lock` prints.

#[test]
fn lock_line_only_for_changed_entries() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("✓ locked: one\n\n"), "{out}");
    assert!(!out.contains("locked: two"), "{out}");
    // A new entry gets its line too.
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third thing.\n  when: always\n"),
    );
    write(p, ".oughta/rigs/three/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("✓ locked: three\n\n"), "{out}");
    assert!(!out.contains("locked: one"), "{out}");
}

#[test]
fn lock_nothing_to_lock() {
    let dir = locked_project();
    let p = dir.path();
    let path = p.join(".oughta/oughta.lock");
    let before = std::fs::metadata(&path).unwrap().modified().unwrap();
    let text = read(p, ".oughta/oughta.lock");
    std::thread::sleep(Duration::from_millis(50));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "Nothing to lock: the lock already matches.\n\nNo requirement changes.\n"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), text);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        before
    );
}

#[test]
fn lock_refusal_lines() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third.\n  when: always\n"),
    );
    write(p, ".oughta/rigs/one/rig.star", "def main(:\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: one — BROKEN: "), "{out}");
    assert!(
        out.contains("✗ not locked: three — no rig yet: build .oughta/rigs/three/rig.star\n"),
        "{out}"
    );
    let dir = project_x(&drill_rig("[(3, Verdict.Pass), (4, Verdict.Fail)]"));
    let (code, out) = lock(dir.path(), &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("✗ not locked: x — drill case 2 expected Fail, got Pass\n"),
        "{out}"
    );
}

#[test]
fn lock_unlocked_wip_line() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing.\n  wip: true"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("- unlocked: one (WIP)\n\n"), "{out}");
    let (_, out) = lock(p, &[]);
    assert!(
        out.starts_with("Nothing to lock: the lock already matches."),
        "{out}"
    );
}

#[test]
fn lock_orphan_folder_lines() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/two/\n"),
        "{out}"
    );

    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &format!(
            "{}drei:\n  intent: Third.\n  when: always\n",
            SPEC.replace("two:", "deux:")
        ),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("! kept orphan rig folder .oughta/rigs/two/: did you rename two to deux or drei? rename the rig folder\n"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/rig.star").exists());
}

#[test]
fn lock_refuses_boundary_change_during_drill() {
    let command = if cfg!(windows) {
        // cmd, not PowerShell: drills have 5 seconds, and PowerShell can take longer to start.
        "[\"cmd\", \"/C\", \"echo hi> .oughta\\\\rigs\\\\x\\\\touched.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo hi > .oughta/rigs/x/touched.txt\"]"
    };
    let dir = project_x(&drill_command_rig(command));
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let (code, out) = lock(p, &[]);
    assert!(p.join(".oughta/rigs/x/touched.txt").exists(), "{out}");
    assert_eq!(code, 1, "{out}");
    assert_eq!(
        out,
        "✗ not locked: the spec, the lock or a rig changed while drill cases ran (a drill probe must only look). Nothing was locked\n"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
}

#[test]
fn e0701_lock_refused_while_runs_hold_the_project_lock() {
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock_shared().unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
    drop(held);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(drift_of(p, "x"), "OK");
    // While another `oughta lock` holds it, what's on disk isn't what that one will leave: read
    // before taking the project lock, it would be written back over that one's lock.
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(p.join(".oughta/run.lock"))
        .unwrap();
    held.lock().unwrap();
    std::fs::write(p.join(".oughta/oughta.lock"), "version: 1\nextra: 1\n").unwrap();
    let (code, out, err) = cmd(p, &["lock"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, "E0701: runs in progress; retry when they finish\n");
}

/// Starts `oughta lock` on a rig whose drill case sleeps, interrupts it, and returns its exit
/// code and stderr, or `None` if it couldn't be interrupted here.
#[cfg(unix)]
fn interrupted_lock(p: &Path) -> Option<(i32, String)> {
    let child = std::process::Command::new(common::bin())
        .arg("lock")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let out = child.wait_with_output().unwrap();
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[cfg(windows)]
fn interrupted_lock(p: &Path) -> Option<(i32, String)> {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ctrl-Break goes through a console: without one (as under a service or a CI runner), make
    // one for the lock to share.
    common::ensure_console();
    let mut child = std::process::Command::new(common::bin())
        .arg("lock")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stderr(std::process::Stdio::piped())
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } != 0;
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let out = child.wait_with_output().unwrap();
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn e0703_lock_interrupted_writes_nothing() {
    let dir = project_x(&drill_command_rig(&sleep_cmd(30)));
    let p = dir.path();
    let before = std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok();
    let started = Instant::now();
    let Some((code, err)) = interrupted_lock(p) else {
        eprintln!("no console to send Ctrl-Break to; skipped");
        return;
    };
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "waited for the drill"
    );
    assert_eq!(code, 130, "{err}");
    assert!(
        err.contains("E0703: interrupted; nothing from this run was written"),
        "{err}"
    );
    assert_eq!(
        std::fs::read_to_string(p.join(".oughta/oughta.lock")).ok(),
        before
    );
}

#[test]
fn lock_summary_entry_format() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: Top.\none:\n  intent: >\n    First\n      thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\nthree:\n  intent: Third.\n  when: always\n";
    write(p, "oughts/top.yaml", spec);
    for n in ["one", "two", "three"] {
        write(p, &format!(".oughta/rigs/{n}/rig.star"), PASSING_RIG);
    }
    write(p, ".oughta/rigs/four/rig.star", CUE_RIG);
    let (code, out) = lock(p, &["one", "two", "three"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Added:\n    one: First thing. (when: always)\n    two: Second thing. (when: always)\n    three: Third. (when: always)\n"),
        "{out}"
    );
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing, changed.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n  wip: true\nfour:\n  intent: Fourth.\n  when: >\n    every\n    hour\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(
            "Requirement changes to relay to the human, in plain words:\n  Added:\n    four: Fourth. (when: every hour)\n  Changed:\n    one: First thing, changed. (when: always)\n  Deactivated (marked WIP, no longer checked):\n    two: Second thing. (when: always)\n  Removed:\n    three\nIntent or when changed, rig unchanged: one\n"
        ),
        "{out}"
    );
}

#[test]
fn lock_keeps_entries_of_untargeted_oughts() {
    let dir = locked_project();
    let p = dir.path();
    let entry = |name: &str| {
        let text = read(p, ".oughta/oughta.lock");
        let start = text.find(&format!("  {name}:\n")).unwrap();
        text[start..].lines().take(4).collect::<Vec<_>>().join("\n")
    };
    let two = entry("two");
    for n in ["one", "two"] {
        write(
            p,
            &format!(".oughta/rigs/{n}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(entry("two"), two);
    assert_eq!(drift_of(p, "one"), "OK");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
}

// What `oughta history` prints.

/// A history line for `x` as JSON text.
fn hline(verdict: &str, reason: &str, probe_ms: Option<u64>, rig: &str, read_at: &str) -> String {
    json!({
        "verdict": verdict, "reason": reason, "cue_ms": null, "probe_ms": probe_ms,
        "read_at": read_at, "intent_hash": "sha256:i", "when_hash": "sha256:w",
        "rig_hash": rig,
    })
    .to_string()
        + "\n"
}

fn with_history(lines: &[String]) -> tempfile::TempDir {
    let dir = project_x(PASSING_RIG);
    write(
        dir.path(),
        ".oughta/rigs/x/state/history.jsonl",
        &lines.concat(),
    );
    dir
}

#[test]
fn history_reading_lines() {
    let dir = with_history(&[
        hline("PASS", "", Some(1234), "sha256:a", "2026-01-01T00:00:01Z"),
        hline("FAIL", "too big", None, "sha256:a", "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(
        lines[0].starts_with("✗ FAIL") && lines[0].contains(" x "),
        "{out}"
    );
    assert!(lines[0].ends_with("d ago · cue"), "{out}");
    assert_eq!(lines[1].trim(), "too big", "{out}");
    assert!(lines[2].starts_with("✓ PASS"), "{out}");
    assert!(lines[2].ends_with("d ago · 1.2s"), "{out}");
}

#[test]
fn history_no_readings_yet() {
    let dir = project_x(PASSING_RIG);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    assert_eq!(out, "no readings yet\n");
}

#[test]
fn history_n_is_at_least_one() {
    let dir = with_history(&[hline(
        "PASS",
        "",
        Some(1),
        "sha256:a",
        "2026-01-01T00:00:01Z",
    )]);
    for extra in [&[][..], &["--stats"], &["--format", "json"]] {
        let (code, out, err) = cmd(dir.path(), &[&["history", "-n", "0"], extra].concat());
        assert_eq!(code, 2, "{extra:?}: {out}{err}");
        assert!(out.is_empty(), "{extra:?}: {out}");
        assert!(
            err.starts_with("error: invalid value '0' for '-n <N>'"),
            "{err}"
        );
    }
    let (code, out, _) = cmd(dir.path(), &["history", "-n", "1"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("✓ PASS"), "{out}");
}

#[test]
fn history_json_lists_readings_oldest_first() {
    let lines = [
        hline("PASS", "", Some(1), "sha256:a", "2026-01-01T00:00:01Z"),
        // Stored fields come out as stored: control characters, DEL included, aren't dropped.
        hline(
            "FAIL",
            "no\u{7f}\u{1b}[31m",
            Some(2),
            "sha256:a",
            "2026-01-01T00:00:02Z",
        ),
        hline("PASS", "", Some(3), "sha256:a", "2026-01-01T00:00:03Z"),
    ];
    let dir = with_history(&lines);
    let (code, out, _) = cmd(dir.path(), &["history", "-n", "2", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    let want: Vec<Value> = lines[1..]
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        v,
        json!({ "history": [ { "name": "x", "readings": want } ] })
    );
}

#[test]
fn history_stats_format() {
    let rig = "sha256:0123456789abcdef0123456789abcdef";
    let dir = with_history(&[
        hline("PASS", "", Some(1000), rig, "2026-01-01T00:00:01Z"),
        hline("PASS", "", Some(3050), rig, "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats"]);
    assert_eq!(code, 0);
    assert!(
        // 3050ms rounds half up to 3.1s, 2025ms down to 2.0s.
        out.contains(" x  rig 0123456789ab · 2 readings · last 3.1s · median 2.0s · max 3.1s\n"),
        "{out}"
    );
    let (code, out, _) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v,
        json!({ "stats": [ { "name": "x", "stats": [ {
            "rig_hash": rig, "readings": 2, "last_probe_ms": 3050,
            "median_probe_ms": 2025, "max_probe_ms": 3050,
        } ] } ] })
    );
}

#[test]
fn history_stats_median_and_skips() {
    let dir = with_history(&[
        hline("PASS", "", Some(100), "sha256:b", "2026-01-01T00:00:01Z"),
        hline("PASS", "", Some(100), "sha256:a", "2026-01-01T00:00:02Z"),
        hline(
            "ERROR",
            "cue failed",
            None,
            "sha256:a",
            "2026-01-01T00:00:03Z",
        ),
        hline("PASS", "", Some(201), "sha256:a", "2026-01-01T00:00:04Z"),
        hline("PASS", "", Some(300), "sha256:b", "2026-01-01T00:00:05Z"),
        hline("PASS", "", Some(50), "sha256:b", "2026-01-01T00:00:06Z"),
    ]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap();
    let stats: Vec<(String, u64, u64)> = v["stats"][0]["stats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["rig_hash"].as_str().unwrap().to_string(),
                s["readings"].as_u64().unwrap(),
                s["median_probe_ms"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        stats,
        [
            ("sha256:b".to_string(), 3, 100),
            ("sha256:a".to_string(), 2, 150),
        ]
    );
    // Hand-edited probe times as large as they go: the mean of the middle two doesn't overflow.
    let dir = with_history(&[
        hline(
            "PASS",
            "",
            Some(u64::MAX - 1),
            "sha256:a",
            "2026-01-01T00:00:01Z",
        ),
        hline(
            "PASS",
            "",
            Some(u64::MAX - 3),
            "sha256:a",
            "2026-01-01T00:00:02Z",
        ),
    ]);
    let (code, out, err) = cmd(dir.path(), &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["stats"][0]["stats"][0]["median_probe_ms"], u64::MAX - 2);
    // Readings with no probe time leave nothing to time: said as such, not as no readings.
    let dir = with_history(&[hline(
        "ERROR",
        "cue failed",
        None,
        "sha256:a",
        "2026-01-01T00:00:01Z",
    )]);
    let (code, out, _) = cmd(dir.path(), &["history", "--stats"]);
    assert_eq!(code, 0);
    assert_eq!(out, "no probe times yet\n");
}

#[test]
fn history_unknown_verdict_shown_as_error() {
    let dir = with_history(&[hline("MAYBE", "", Some(10), "sha256:a", "yesterday")]);
    let (code, out, _) = cmd(dir.path(), &["history"]);
    assert_eq!(code, 0);
    let line = out.lines().next().unwrap();
    assert!(line.starts_with("✗ ERROR"), "{out}");
    assert!(line.ends_with(" x  yesterday · 0.0s"), "{out}");
}

#[test]
fn history_unreadable_line_warning() {
    let dir = with_history(&[
        hline("PASS", "", Some(10), "sha256:a", "2026-01-01T00:00:01Z"),
        "not a reading\n".into(),
        "\n".into(),
        hline("PASS", "", Some(20), "sha256:a", "2026-01-01T00:00:02Z"),
    ]);
    let (code, out, err) = cmd(dir.path(), &["history", "--format", "json"]);
    assert_eq!(code, 0);
    assert_eq!(
        err,
        "warning: skipped unreadable line 2 of .oughta/rigs/x/state/history.jsonl\n"
    );
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["history"][0]["readings"].as_array().unwrap().len(), 2);
}

// State files.

#[test]
fn ought_lock_holds_the_run_pid() {
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd(4)
    );
    let dir = project_x(&rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let mut child = std::process::Command::new(common::bin())
        .arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let path = p.join(".oughta/rigs/x/state/.lock");
    let started = Instant::now();
    let mut seen = String::new();
    while started.elapsed() < Duration::from_secs(4) {
        // Windows doesn't let other processes read a locked range; the file is read after.
        if let Ok(text) = std::fs::read_to_string(&path)
            && !text.trim().is_empty()
        {
            seen = text;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let id = child.id();
    child.wait().unwrap();
    if seen.is_empty() {
        seen = std::fs::read_to_string(&path).unwrap();
    }
    assert_eq!(seen.trim(), id.to_string());
}

#[test]
fn state_json_files_format() {
    let rig = "def probe(ctx: Context[str]) -> Verdict:\n    ctx.write_store(\"kept\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_x(rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 0);
    for f in ["last.json", "store.json"] {
        let text = read(p, &format!(".oughta/rigs/x/state/{f}"));
        assert!(
            text.starts_with("{\n  \"") && text.ends_with("\n}\n"),
            "{f}: {text}"
        );
    }
    let store: Value = serde_json::from_str(&read(p, ".oughta/rigs/x/state/store.json")).unwrap();
    let keys: Vec<&String> = store.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["intent_hash", "when_hash", "rig_hash", "value"]);
    assert_eq!(store["value"], "kept");
    let history = read(p, ".oughta/rigs/x/state/history.jsonl");
    assert!(history.ends_with('\n'));
    let lines: Vec<&str> = history.lines().collect();
    assert_eq!(lines.len(), 2, "{history}");
    for l in lines {
        assert!(serde_json::from_str::<Value>(l).unwrap().is_object(), "{l}");
    }
}

#[test]
fn state_unknown_field_is_damaged() {
    let rig = "def probe(ctx: Context[str]) -> Verdict:\n    had = ctx.read_store()\n    ctx.write_store(\"kept\")\n    if had == None:\n        return Verdict.Fail(\"no store\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_x(rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 1, "no store yet");
    assert_eq!(cmd(p, &["run"]).0, 0, "store kept");
    assert_eq!(status_json(p)["x"]["verdict"], "PASS");
    let add_field = |f: &str| {
        let rel = format!(".oughta/rigs/x/state/{f}");
        let mut v: Value = serde_json::from_str(&read(p, &rel)).unwrap();
        v["extra"] = json!(1);
        write(p, &rel, &serde_json::to_string_pretty(&v).unwrap());
    };
    add_field("last.json");
    assert_eq!(status_json(p)["x"]["verdict"], Value::Null);
    add_field("store.json");
    assert_eq!(cmd(p, &["run"]).0, 1, "the damaged store reads as None");
}

#[test]
fn e0702_state_must_be_ignored() {
    let message = "E0702: the rigs' state/ folders aren't git-ignored, and probe output can contain secrets. Run `oughta init` to restore .oughta/.gitignore, or remove any `!` rule that un-ignores them\n";
    let dir = project_x(PASSING_RIG);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let gitignore = read(p, ".oughta/.gitignore");
    std::fs::remove_file(p.join(".oughta/.gitignore")).unwrap();
    for command in ["run", "drill"] {
        let (code, out, err) = cmd(p, &[command]);
        assert_eq!(code, 2, "{command}");
        assert_eq!(out, "", "{command}");
        assert_eq!(err, message, "{command}");
    }
    write(p, ".oughta/.gitignore", &gitignore);
    assert_eq!(cmd(p, &["run"]).0, 0);
    write(p, ".oughta/rigs/.gitignore", "!*/state/\n");
    let (code, _, err) = cmd(p, &["run"]);
    assert_eq!(code, 2);
    assert_eq!(err, message);
}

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
