//! Spec names, order and documents, lock reading and refusals, status views, history order and
//! skips before a first reading.

mod common;

use std::path::Path;

use common::{PASSING_RIG, lock, oughta, read, status_json, write};

const SPEC: &str = "intent: Top.\none:\n  intent: First   thing,\n    spread out.\n  when: \"  always \"\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta ARGS` in `p`, returning (exit code, stdout, stderr).
fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The names `status --format json` lists, in order.
fn names(p: &Path) -> Vec<String> {
    let (code, out, err) = run(p, &["status", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn reserved_names_exact() {
    for name in [
        "com0",
        "com10",
        "lpt0",
        "lpt10",
        "nul1",
        "console",
        "auxiliary",
    ] {
        let dir = common::project();
        let p = dir.path();
        let key = format!("intent: x\n{name}:\n  intent: y\n  when: always\n");
        let as_file = format!("oughts/{name}.yaml");
        let as_dir = format!("oughts/{name}/b.yaml");
        let ought = "intent: z\nwhen: always\n";
        for (rel, text) in [
            ("oughts/a.yaml", key.as_str()),
            (as_file.as_str(), ought),
            (as_dir.as_str(), ought),
        ] {
            let _ = std::fs::remove_dir_all(p.join("oughts"));
            write(p, rel, text);
            let (code, _, err) = run(p, &["status"]);
            assert_eq!(code, 0, "{rel}: {err}");
            assert!(names(p).contains(&name.to_string()), "{rel}");
        }
    }
}

#[test]
fn entries_in_byte_order() {
    let dir = common::project();
    let p = dir.path();
    for file in ["ab.yaml", "a_c.yaml", "a1.yaml", "a.yaml", "a_b/x.yaml"] {
        write(p, &format!("oughts/{file}"), "intent: x\nwhen: always\n");
    }
    assert_eq!(names(p), ["a", "a1", "a_b", "x", "a_c", "ab"]);
}

#[test]
fn one_yaml_document() {
    let dir = common::project();
    let p = dir.path();
    for text in [
        "intent: a\nwhen: always\n---\nintent: b\nwhen: always\n",
        "intent: a\nwhen: always\n---\n",
    ] {
        write(p, "oughts/m.yaml", text);
        let (code, out, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{out}");
        let (at, message) = err.trim_end().split_once(": a spec").unwrap();
        assert!(at.starts_with("E0301: oughts/m.yaml:"), "{err}");
        assert_eq!(
            message, " file holds one YAML document; this one has several",
            "{err}"
        );
    }
    write(p, "oughts/m.yaml", "---\nintent: a\nwhen: always\n...\n");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(names(p), ["m"]);
}

#[test]
fn lock_rewritten_in_its_layout() {
    let dir = locked_project();
    let p = dir.path();
    let canonical = read(p, ".oughta/oughta.lock");
    let crlf = canonical.replace('\n', "\r\n");
    let loose = format!(
        "# hand-written\n{}\n",
        canonical
            .replace('"', "")
            .replace("version: 1\n", "version: 1\n\n")
    );
    for text in [crlf, loose] {
        write(p, ".oughta/oughta.lock", &text);
        assert_eq!(status_json(p)["one"]["drift"], "OK", "{text}");
        let (code, out) = lock(p, &[]);
        assert_eq!(code, 0, "{out}");
        assert!(
            out.starts_with("Nothing to lock: the lock already matches.\n"),
            "{out}"
        );
        assert_eq!(read(p, ".oughta/oughta.lock"), canonical);
    }
}

#[test]
fn lock_conflict_checked_first() {
    let dir = locked_project();
    let p = dir.path();
    for text in [
        "version: 9\n<<<<<<< ours\nnew: 1\n=======\nnew: 2\n>>>>>>> theirs\n",
        "version: [\n<<<<<<< ours\n",
    ] {
        write(p, ".oughta/oughta.lock", text);
        let (code, _, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{text}");
        assert!(err.starts_with("E0501:"), "{text}: {err}");
    }
}

#[test]
fn lock_refused_keeps_old_entry() {
    let dir = locked_project();
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    // BROKEN: a rig that doesn't parse.
    write(p, ".oughta/rigs/two/rig.star", "garbage(\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: two — BROKEN:"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    // A mismatched drill case, on a STALE ought.
    write(
        p,
        ".oughta/rigs/two/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("Second thing.", "Second thing, changed."),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("✗ not locked: two — drill case"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    assert_eq!(status_json(p)["two"]["drift"], "STALE");
}

#[test]
fn status_target_views() {
    let dir = locked_project();
    let p = dir.path();
    let (code, twice, _) = run(p, &["status", "one", "one"]);
    assert_eq!(code, 0);
    let (_, once, _) = run(p, &["status", "one"]);
    assert_eq!(twice, once);
    assert_eq!(once.lines().count(), 1, "{once}");
    let (_, text, _) = run(p, &["status", "two", "top"]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    let name_at = |l: &str, name: &str| {
        let at = l.find(name).unwrap();
        assert_eq!(&l[at..at + name.len()], name);
        l[..at].chars().count()
    };
    // Each target is its own view, in the order given, the target unindented.
    let base = name_at(lines[0], "two");
    assert_eq!(name_at(lines[1], "top"), base, "{text}");
    assert_eq!(name_at(lines[2], "one"), base + 2, "{text}");
    assert_eq!(name_at(lines[3], "two"), base + 2, "{text}");
    // --depth counts within each view: a target under another target doesn't show in that one's
    // view beyond its depth, in either order.
    for args in [["one", "top"], ["top", "one"]] {
        let (code, text, _) = run(p, &["status", args[0], args[1], "--depth", "0"]);
        assert_eq!(code, 0);
        let shown: Vec<&str> = text
            .lines()
            .map(|l| l.split_whitespace().nth(2).unwrap())
            .collect();
        assert_eq!(shown, args, "{text}");
    }
}

#[test]
fn status_depth_with_drift() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/deep/x.yaml",
        "intent: d\nthree:\n  intent: Third.\n  when: always\n",
    );
    let (code, text, _) = run(p, &["status", "--drift", "MISSING", "--depth", "1"]);
    assert_eq!(code, 0);
    let shown: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(shown, ["deep"], "{text}");
}

#[test]
fn status_json_prose_normalized() {
    let dir = locked_project();
    let p = dir.path();
    let s = status_json(p);
    assert_eq!(s["one"]["intent"], "First thing, spread out.");
    assert_eq!(s["one"]["when"], "always");
    let (_, text, _) = run(p, &["status", "one", "-v"]);
    assert!(text.contains("intent: First thing, spread out."), "{text}");
    assert!(text.contains("when: always"), "{text}");
}

#[test]
fn history_grouped_by_ought() {
    let dir = locked_project();
    let p = dir.path();
    for _ in 0..2 {
        let (code, out, err) = run(p, &["run"]);
        assert_eq!(code, 0, "{out}{err}");
    }
    // Interleave the times: a later reading of `one` only.
    let (code, out, err) = run(p, &["run", "one"]);
    assert_eq!(code, 0, "{out}{err}");
    let (_, text, _) = run(p, &["history"]);
    let order: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(order, ["one", "one", "one", "two", "two"], "{text}");
    let (_, text, _) = run(p, &["history", "two", "one"]);
    let order: Vec<&str> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect();
    assert_eq!(order, ["one", "one", "one", "two", "two"], "{text}");
    // Within each ought, newest first: readings with interleaved times and distinct verdicts.
    let line = |verdict: &str, hour: u32| {
        format!(
            "{{\"verdict\":\"{verdict}\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":1,\"read_at\":\"2026-01-01T0{hour}:00:00Z\",\"intent_hash\":\"sha256:i\",\"when_hash\":\"sha256:w\",\"rig_hash\":\"sha256:r\"}}\n"
        )
    };
    write(
        p,
        ".oughta/rigs/one/state/history.jsonl",
        &[line("PASS", 1), line("FAIL", 3), line("UNKNOWN", 5)].concat(),
    );
    write(
        p,
        ".oughta/rigs/two/state/history.jsonl",
        &[line("ERROR", 2), line("PASS", 4)].concat(),
    );
    let (_, text, _) = run(p, &["history"]);
    let order: Vec<(&str, &str)> = text
        .lines()
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            (words[2], words[1])
        })
        .collect();
    assert_eq!(
        order,
        [
            ("one", "UNKNOWN"),
            ("one", "FAIL"),
            ("one", "PASS"),
            ("two", "PASS"),
            ("two", "ERROR")
        ],
        "{text}"
    );
}

#[test]
fn skip_before_first_reading() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/sk.yaml", "intent: s\nwhen: hourly\n");
    write(
        p,
        ".oughta/rigs/sk/rig.star",
        "def cue(ctx: Context) -> bool:\n    return False\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    run(p, &["run", "sk"]);
    let state = p.join(".oughta/rigs/sk/state");
    assert!(!state.join("last.json").exists());
    assert!(!state.join("history.jsonl").exists());
    let (_, text, _) = run(p, &["status", "sk"]);
    assert!(
        text.contains("OK") && text.contains("not read yet"),
        "{text}"
    );
    let (_, text, _) = run(p, &["history", "sk"]);
    assert!(text.contains("no readings yet"), "{text}");
}

#[test]
fn history_reads_unknown_fields() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out, err) = run(p, &["run", "one"]);
    assert_eq!(code, 0, "{out}{err}");
    for file in ["history.jsonl", "last.json"] {
        let rel = format!(".oughta/rigs/one/state/{file}");
        let text = read(p, &rel).replacen('{', "{\"added_later\": 1,", 1);
        write(p, &rel, &text);
    }
    // history still reads the line...
    let (code, text, err) = run(p, &["history", "one"]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("PASS") && text.contains("one"), "{text}");
    assert!(!err.contains("warning"), "{err}");
    // ...while last.json counts as damaged: no previous verdict.
    let (_, text, _) = run(p, &["status", "one"]);
    assert!(text.contains("not read yet"), "{text}");
}

#[test]
fn dot_yaml_file_name() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/.yaml", "intent: x\nwhen: always\n");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2);
    assert_eq!(
        err.trim_end(),
        "E0310: oughts/.yaml: `` is not a valid ought name. Names are lowercase letters, digits and `_`"
    );
}

#[test]
fn oughts_file_refused() {
    let dir = common::project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join("oughts")).unwrap();
    write(p, "oughts", "intent: x\nwhen: always\n");
    for args in [
        &["status"][..],
        &["run"],
        &["drill"],
        &["lock"],
        &["history"],
        &["init"],
    ] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert_eq!(
            err.trim_end(),
            "E0314: oughts is a file; the spec is the directory oughts/, holding .yaml files. Move the file into oughts/ as a .yaml file",
            "{args:?}"
        );
    }
}

#[test]
fn dangling_oughts_link_refused() {
    // A link to a folder that's gone, such as one moved away or on a drive that isn't there:
    // oughts/ itself, or a folder inside it.
    for linked in ["oughts", "oughts/top"] {
        let dir = locked_project();
        let p = dir.path();
        if linked == "oughts/top" {
            std::fs::rename(p.join("oughts/top.yaml"), p.join("top")).unwrap();
            std::fs::create_dir(p.join("oughts/top")).unwrap();
            std::fs::rename(p.join("top"), p.join("oughts/top/inner.yaml")).unwrap();
        }
        let link = linked
            .split('/')
            .fold(p.to_path_buf(), |path, c| path.join(c));
        let elsewhere = p.join("elsewhere");
        std::fs::rename(&link, &elsewhere).unwrap();
        #[cfg(windows)]
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&elsewhere)
            .output()
            .is_ok_and(|o| o.status.success());
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&elsewhere, &link).is_ok();
        assert!(made, "can't make a link");
        assert_eq!(run(p, &["status"]).0, 0, "{linked}");
        std::fs::remove_dir_all(&elsewhere).unwrap();
        // Not a smaller spec, whose missing oughts lock would drop, removing their rigs.
        for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(err.starts_with("E0104: "), "{linked} {args:?}: {err}");
            let (path, _) = err[7..].rsplit_once(": ").unwrap();
            assert!(path.replace('\\', "/").ends_with(linked), "{err}");
        }
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
    // A spec file that is a link to nothing, under any name a spec file could have.
    for linked in ["oughts/top.yaml", "oughts/top.YAML", "oughts/top.yml"] {
        let dir = locked_project();
        let p = dir.path();
        std::fs::remove_file(p.join("oughts/top.yaml")).unwrap();
        let link = linked
            .split('/')
            .fold(p.to_path_buf(), |path, c| path.join(c));
        // A file symlink where the system allows one (on Windows it needs developer mode).
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(p.join("gone.yaml"), &link).is_err() {
            link_to(&p.join("gone"), &link);
        }
        #[cfg(unix)]
        link_to(&p.join("gone.yaml"), &link);
        for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(err.starts_with("E0104: "), "{linked} {args:?}: {err}");
            let (path, _) = err[7..].rsplit_once(": ").unwrap();
            assert!(path.replace('\\', "/").ends_with(linked), "{err}");
        }
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
}

/// Links `link` to `target`, which needn't exist: a junction on Windows, a symlink elsewhere.
fn link_to(target: &Path, link: &Path) {
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link).is_ok();
    assert!(made, "can't make a link");
}

#[test]
fn dangling_lock_link_refused() {
    // Read as no lock, every ought would be MISSING and lock would write over the link.
    let dir = locked_project();
    let p = dir.path();
    let lock_file = p.join(".oughta").join("oughta.lock");
    std::fs::remove_file(&lock_file).unwrap();
    // A file symlink where the system allows one (on Windows it needs developer mode).
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(p.join("gone.lock"), &lock_file).is_err() {
        link_to(&p.join("gone"), &lock_file);
    }
    #[cfg(unix)]
    link_to(&p.join("gone.lock"), &lock_file);
    for args in [&["status"][..], &["run"], &["drill"], &["lock"]] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(err.starts_with("E0104: "), "{args:?}: {err}");
        let (path, _) = err[7..].rsplit_once(": ").unwrap();
        assert!(
            path.replace('\\', "/").ends_with("/.oughta/oughta.lock"),
            "{err}"
        );
    }
    assert!(lock_file.symlink_metadata().is_ok() && !lock_file.exists());
}

#[test]
fn dangling_links_that_hold_no_oughts_ignored() {
    // Emacs marks a file it's editing with a link to nothing, `.#NAME`; other names that can't
    // be an ought or hold one are skipped like the files they'd be.
    let dir = locked_project();
    let p = dir.path();
    let oughts = p.join("oughts");
    for name in [".#top.yaml", ".#notes.md", "README.md", "Old-Notes"] {
        link_to(&p.join("user@host.4242"), &oughts.join(name));
    }
    for args in [&["status"][..], &["drill"], &["lock"]] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 0, "{args:?}: {out}{err}");
    }
    assert!(p.join(".oughta/rigs/one/rig.star").is_file());
    // A link to nothing that could be an ought or hold some is refused.
    for name in ["extra.yaml", "extra.YML", "extra"] {
        let link = oughts.join(name);
        link_to(&p.join("gone"), &link);
        let (code, out, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{name}: {out}{err}");
        assert!(err.starts_with("E0104: "), "{name}: {err}");
        #[cfg(windows)]
        std::fs::remove_dir(&link).unwrap();
        #[cfg(unix)]
        std::fs::remove_file(&link).unwrap();
    }
}

/// What git writes for a symbolic link with `core.symlinks` off: a plain file holding the
/// link's target, with no line break.
fn placeholder(p: &Path, rel: &str, target: &str) {
    std::fs::write(p.join(rel), target).unwrap();
}

#[test]
fn g27_links_checked_out_as_files_refused() {
    // Each case moves the spec behind a link that git checked out as a plain file: a folder link
    // in oughts/, one in a folder with nothing else, a file link, and oughts/ itself.
    for (linked, target) in [
        ("oughts/top", "../elsewhere"),
        ("oughts/group/top", "../../elsewhere"),
        ("oughts/top.yaml", "../elsewhere/top.yaml"),
        ("oughts", "elsewhere"),
    ] {
        let dir = locked_project();
        let p = dir.path();
        if linked == "oughts" {
            std::fs::rename(p.join("oughts"), p.join("elsewhere")).unwrap();
        } else {
            std::fs::create_dir(p.join("elsewhere")).unwrap();
            std::fs::rename(p.join("oughts/top.yaml"), p.join("elsewhere/top.yaml")).unwrap();
            std::fs::create_dir_all(p.join(linked).parent().unwrap()).unwrap();
        }
        placeholder(p, linked, target);
        for args in [
            &["status"][..],
            &["run"],
            &["drill"],
            &["lock"],
            &["history"],
        ] {
            let (code, out, err) = run(p, args);
            assert_eq!(code, 2, "{linked} {args:?}: {out}{err}");
            assert!(
                err.starts_with(&format!("E0315: {linked}: ")),
                "{linked} {args:?}: {err}"
            );
        }
        // Not a smaller spec, whose missing oughts lock would drop, removing their rigs.
        assert!(p.join(".oughta/rigs/one/rig.star").is_file(), "{linked}");
        assert!(p.join(".oughta/rigs/two/rig.star").is_file(), "{linked}");
        assert!(read(p, ".oughta/oughta.lock").contains("one:"), "{linked}");
    }
}

#[test]
fn spec_e0315_link_checked_out_as_a_file() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::create_dir(p.join("elsewhere")).unwrap();
    // Files that aren't a link's placeholder are read as before: a line break, a name that can't
    // be an ought or a folder of them, a path that doesn't exist, no content.
    placeholder(p, "oughts/ends_in_a_line_break", "../elsewhere\n");
    placeholder(p, "oughts/two_lines", "../elsewhere\n../elsewhere");
    placeholder(p, "oughts/README.md", "../elsewhere");
    placeholder(p, "oughts/.#top", "../elsewhere");
    placeholder(p, "oughts/notes", "../nowhere");
    placeholder(p, "oughts/plain_words", "see the docs");
    placeholder(p, "oughts/empty", "");
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(names(p), ["top", "one", "two"]);
    // The message names the file and the path, and says how to get the link back.
    placeholder(p, "oughts/linked", "../elsewhere");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2);
    assert_eq!(
        err.trim_end(),
        "E0315: oughts/linked: a symbolic link checked out as a plain file: it holds only the path `../elsewhere`, so the spec would miss what it links to. Turn on links with `git config core.symlinks true` (on Windows, also Developer Mode or git run as administrator), then run `git checkout -- oughts/linked` from the project root"
    );
    std::fs::remove_file(p.join("oughts/linked")).unwrap();
    // Named like an ought file in any capitals, or as a `.yml` file, it's a link all the same.
    for name in ["Linked.YAML", "linked.yml"] {
        let rel = format!("oughts/{name}");
        placeholder(p, &rel, "../elsewhere");
        let (code, _, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{name}");
        assert!(err.starts_with(&format!("E0315: {rel}: ")), "{err}");
        std::fs::remove_file(p.join(&rel)).unwrap();
    }
    // `oughta init` says the same of `oughts` itself.
    let dir = common::project();
    let p = dir.path();
    std::fs::rename(p.join("oughts"), p.join("elsewhere")).unwrap();
    placeholder(p, "oughts", "elsewhere");
    let (code, _, err) = run(p, &["init"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("E0315: oughts: "), "{err}");
}

#[test]
fn is_running_missing_path() {
    let dir = locked_project();
    let p = dir.path();
    let gone = p.join("no_such_dir");
    for args in [&["lock"][..], &["run", "one"], &["drill", "one"]] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", &gone)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn lock_reruns_drill_cases() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    // The drill probe passes unless OUGHTA_DRILL_FAILS is set.
    write(
        p,
        ".oughta/rigs/two/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(param: int, OUGHTA_DRILL_FAILS: str = \"\") -> Verdict:\n    if OUGHTA_DRILL_FAILS or param == 2:\n        return Verdict.Fail(\"told to\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let before = read(p, ".oughta/oughta.lock");
    assert_eq!(status_json(p)["two"]["drift"], "OK");
    // Nothing changed, but lock runs the drill cases of the OK ought again and refuses it.
    let out = oughta(p)
        .arg("lock")
        .env("OUGHTA_DRILL_FAILS", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert_eq!(
        text,
        "✗ not locked: two — drill case 1 expected Pass, got Fail (told to)\n\nNo requirement changes.\n"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    assert_eq!(status_json(p)["two"]["drift"], "OK");
}
