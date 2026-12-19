//! The spec loader, the lock file, prose and file hashing, the project root and the
//! E01xx, E03xx and E05xx errors, one test per `spec_*` ought.

mod common;

use std::path::Path;

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use sha2::{Digest, Sha256};

/// `oughta ARGS` in `p`: (exit code, stdout, stderr).
fn run(p: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The stderr of `oughta status` on a fresh project with these files; it must exit 2.
fn status_error(files: &[(&str, &[u8])]) -> String {
    let dir = common::project();
    for (rel, bytes) in files {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
    let (code, out, err) = run(dir.path(), &["status"]);
    assert_eq!(code, 2, "stdout: {out}\nstderr: {err}");
    assert_eq!(err.lines().count(), 1, "one line: {err}");
    err.trim_end().to_string()
}

/// The error for a single spec file `oughts/a.yaml` holding `text`.
fn file_error(text: &str) -> String {
    status_error(&[("oughts/a.yaml", text.as_bytes())])
}

/// The stdout of `oughta status` on a fresh project with these files; it must exit 0.
fn status_ok(p: &Path) -> String {
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "stderr: {err}");
    out
}

fn sha256(bytes: &[u8]) -> String {
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

// --- spec_errors ---

#[test]
fn spec_error_locations() {
    let err = status_error(&[("oughts/Bad/x.yaml", b"intent: x\nwhen: always\n")]);
    assert!(err.starts_with("E0310: oughts/Bad/: `Bad`"), "{err}");
    let err = status_error(&[("oughts/sub/Bad.yaml", b"intent: x\nwhen: always\n")]);
    assert!(
        err.starts_with("E0310: oughts/sub/Bad.yaml: `Bad`"),
        "{err}"
    );
    let err = status_error(&[(
        "oughts/sub/deeper/a.yaml",
        b"intent: x\n\nBad:\n  intent: y\n  when: always\n",
    )]);
    assert!(
        err.starts_with("E0310: oughts/sub/deeper/a.yaml:3: `Bad`"),
        "{err}"
    );
    let err = status_error(&[(
        "oughts/sub/a.yaml",
        b"intent: x\nb:\n  intent: y\n  when: always\n  wip: maybe\n",
    )]);
    assert!(err.starts_with("E0307: oughts/sub/a.yaml:5: "), "{err}");
}

#[test]
fn spec_e0301_invalid_yaml() {
    let err = file_error("intent: x\nb:\n  intent: [y\n  when: always\n");
    assert!(err.starts_with("E0301: oughts/a.yaml:"), "{err}");
    assert!(err.contains(": invalid YAML: "), "{err}");
    let err =
        file_error("intent: x\nb:\n  intent: y\n  when: always\nb:\n  intent: z\n  when: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:5: invalid YAML: "),
        "{err}"
    );
    let err = file_error("intent: x\nb:\n  intent: y\n  intent: z\n  when: always\n");
    assert!(
        err.starts_with("E0301: oughts/a.yaml:4: invalid YAML: "),
        "{err}"
    );
}

#[test]
fn spec_e0301_plain_parser_messages() {
    // The position is given once, in front, and no hint names the parser's own settings.
    assert_eq!(
        file_error("intent: x\nb:\n  intent: y\n  when: always\nb:\n  intent: z\n  when: always\n"),
        "E0301: oughts/a.yaml:5: invalid YAML: duplicate mapping key `b` is not allowed here"
    );
    assert_eq!(
        file_error("intent: x\nb: c: d\n"),
        "E0301: oughts/a.yaml:2: invalid YAML: mapping values are not allowed in this context"
    );
    // A file whose aliases expand past what a spec file may hold.
    let mut bomb = String::from("a: &a [x, x, x, x, x, x, x, x, x]\n");
    for (n, prev) in ('b'..='j').zip('a'..) {
        let refs = vec![format!("*{prev}"); 9].join(", ");
        bomb.push_str(&format!("{n}: &{n} [{refs}]\n"));
    }
    bomb.push_str("intent: x\nwhen: always\n");
    let err = file_error(&bomb);
    assert!(
        err.starts_with("E0301: oughts/a.yaml:")
            && err.ends_with(": too large to read; split it into smaller files"),
        "{err}"
    );
}

#[test]
fn spec_e0301_not_utf8() {
    assert_eq!(
        status_error(&[("oughts/a.yaml", b"intent: x\nwhen: caf\xe9\n")]),
        "E0301: oughts/a.yaml:2: not UTF-8 text; save the file as UTF-8"
    );
    // A file saved as UTF-16, as some Windows editors do.
    let utf16: Vec<u8> = [0xfeff_u16]
        .into_iter()
        .chain("intent: x\nwhen: always\n".encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(
        status_error(&[("oughts/a.yaml", &utf16)]),
        "E0301: oughts/a.yaml:1: not UTF-8 text; save the file as UTF-8"
    );
}

#[test]
fn spec_e0301_nested_too_deep() {
    const WANT: &str = "nested more than 64 levels deep; flatten it, or move child oughts into a directory of their own";
    // Brackets: the file's map, b's map and `lists` lists make lists + 2 levels.
    let brackets = |lists: usize| {
        file_error(&format!(
            "intent: x\nb:\n  intent: y\n  when: always\n  notes: {}{}\n",
            "[".repeat(lists),
            "]".repeat(lists)
        ))
    };
    for lists in [63, 70] {
        assert_eq!(brackets(lists), format!("E0301: oughts/a.yaml:5: {WANT}"));
    }
    // 64 levels pass the depth check: the error is about notes not being a field.
    let err = brackets(62);
    assert!(err.starts_with("E0303: oughts/a.yaml:5: `notes`"), "{err}");
    // An ought tree, one map per level: the file's map and `maps` maps under it.
    let tree = |maps: usize| {
        let mut tree = String::new();
        for level in 0..maps {
            let pad = "  ".repeat(level);
            tree.push_str(&format!("{pad}intent: x\n{pad}o{level}:\n"));
        }
        let pad = "  ".repeat(maps);
        tree.push_str(&format!("{pad}intent: y\n{pad}when: always\n"));
        tree
    };
    // 65 levels: refused at the line of the 65th map.
    for maps in [64, 70] {
        assert_eq!(
            file_error(&tree(maps)),
            format!("E0301: oughts/a.yaml:129: {WANT}")
        );
    }
    // 64 levels load.
    let dir = common::project();
    write(dir.path(), "oughts/a.yaml", &tree(63));
    assert!(status_ok(dir.path()).contains(" o62"));
}

#[test]
fn spec_e0302_yml_anywhere() {
    let err = status_error(&[("oughts/drafts/old.yml", b"intent: x\nwhen: always\n")]);
    assert_eq!(
        err,
        "E0302: oughts/drafts/old.yml: spec files end in `.yaml`; rename this file to `.yaml`"
    );
    // Any other capitalization of .yaml or .yml is the same mistake.
    for name in ["a.YAML", "a.Yaml", "a.YML", "drafts/b.yMl"] {
        let err = status_error(&[(
            &format!("oughts/{name}"),
            b"intent: x
when: always
",
        )]);
        assert_eq!(
            err,
            format!("E0302: oughts/{name}: spec files end in `.yaml`; rename this file to `.yaml`")
        );
    }
}

#[test]
fn spec_e0303_not_a_field() {
    for (value, line) in [("text", 3), ("5", 3), ("[a, b]", 3), ("", 3), ("true", 3)] {
        let err = file_error(&format!("intent: x\nwhen: always\nchild: {value}\n"));
        assert_eq!(
            err,
            format!(
                "E0303: oughts/a.yaml:{line}: `child` is not a field, and a child ought must be a map. The fields are intent, when and wip"
            )
        );
    }
}

#[test]
fn spec_e0304_intent() {
    let err = file_error("when: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml: ought `a` needs an `intent`: a non-empty string"
    );
    let err = file_error("intent: x\nb:\n  when: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml:2: ought `b` needs an `intent`: a non-empty string"
    );
    for value in ["''", "'  '", "", "5", "[x]", "{k: v}", "true"] {
        let err = file_error(&format!(
            "intent: x\nb:\n  intent: {value}\n  when: always\n"
        ));
        assert_eq!(
            err, "E0304: oughts/a.yaml:3: ought `b` needs an `intent`: a non-empty string",
            "{value}"
        );
    }
}

#[test]
fn spec_e0305_when() {
    for value in ["''", "'  '", "", "5", "[x]", "{k: v}", "true"] {
        let err = file_error(&format!("intent: x\nwhen: {value}\n"));
        assert_eq!(
            err, "E0305: oughts/a.yaml:2: `when` of `a` must be a non-empty string",
            "{value}"
        );
    }
    for value in ["Always", "ALWAYS", "' Always '"] {
        let err = file_error(&format!("intent: x\nwhen: {value}\n"));
        assert_eq!(
            err,
            "E0305: oughts/a.yaml:2: `when` of `a` must be a non-empty string; write `always` exactly, in lowercase",
            "{value}"
        );
    }
}

#[test]
fn spec_e0307_wip() {
    for value in ["yes", "no", "on", "off", "1", "0", "'true'", "", "[true]"] {
        let err = file_error(&format!("intent: x\nwhen: always\nwip: {value}\n"));
        assert_eq!(
            err, "E0307: oughts/a.yaml:3: `wip` of `a` must be true or false",
            "{value}"
        );
    }
}

#[test]
fn spec_e0309_empty_file() {
    for text in [
        "",
        "   \n\t\n",
        "# only a comment\n",
        "---\n# notes\n\n---\n",
        // With a UTF-8 byte order mark, as some Windows editors save files.
        "\u{feff}",
        "\u{feff}# only a comment\n",
        "...\n",
        "---\n...\n",
        // A comment on a marker's line.
        "--- # notes\n",
        "---\n...\t# end\n",
    ] {
        let err = file_error(text);
        assert_eq!(
            err,
            "E0309: oughts/a.yaml: the file is empty; a spec file holds an ought: at least an `intent`",
            "{text:?}"
        );
    }
}

#[test]
fn spec_e0311_says_why() {
    let err = file_error("intent: x\ncom1:\n  intent: y\n  when: always\n");
    assert_eq!(
        err,
        "E0311: oughts/a.yaml:2: `com1` can't be an ought name: it's reserved on Windows, and every name becomes a rig folder"
    );
    let err = status_error(&[("oughts/wip.yaml", b"intent: x\nwhen: always\n")]);
    assert_eq!(
        err,
        "E0311: oughts/wip.yaml: `wip` can't be an ought name: it's a field name, so it can never be a key"
    );
    let err = status_error(&[("oughts/null.yaml", b"intent: x\nwhen: always\n")]);
    assert_eq!(
        err,
        "E0311: oughts/null.yaml: `null` can't be an ought name: YAML reads it as no value, so it can never be a key in the spec or the lock"
    );
}

#[test]
fn spec_e0312_first_and_second() {
    let concrete = b"intent: x\nsame:\n  intent: y\n  when: always\n";
    let err = status_error(&[("oughts/b.yaml", concrete), ("oughts/a.yaml", concrete)]);
    assert_eq!(
        err,
        "E0312: ought name `same` is used twice: at oughts/a.yaml:2 and at oughts/b.yaml:2. Names are unique across the whole spec"
    );
    let err = status_error(&[
        (
            "oughts/machines.yaml",
            b"intent: x\nm:\n  intent: y\n  when: always\n",
        ),
        ("oughts/machines/n.yaml", b"intent: x\nwhen: always\n"),
    ]);
    assert!(
        err.contains("at oughts/machines/ and at oughts/machines.yaml."),
        "{err}"
    );
}

#[test]
fn spec_e0313_not_a_map() {
    for text in ["- intent: x\n", "hello\n", "5\n", "true\n", "~\n", "null\n"] {
        let err = file_error(text);
        assert_eq!(
            err, "E0313: oughts/a.yaml: a spec file must hold a map of fields and child oughts",
            "{text:?}"
        );
    }
}

// --- spec_loading ---

#[test]
fn spec_crlf_and_bom_load_alike() {
    let dir = common::project();
    let p = dir.path();
    let lf = "intent: >\n  The thing works,\n  every time.\nwhen: |\n  whenever\n  it changes\n";
    write(p, "oughts/a.yaml", lf);
    let rig = PASSING_RIG
        .replace(
            "def main",
            "def cue(ctx: Context) -> bool:
    return True

def main",
        )
        .replace("Rig()", "Rig().cue(cue)");
    write(p, ".oughta/rigs/a/rig.star", &rig);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let locked = read(p, ".oughta/oughta.lock");
    let crlf = lf.replace('\n', "\r\n");
    for text in [
        crlf.clone(),
        format!("\u{feff}{lf}"),
        format!("\u{feff}{crlf}"),
    ] {
        write(p, "oughts/a.yaml", &text);
        assert_eq!(drift_of(p, "a"), "OK", "{text:?}");
        let (code, out) = lock(p, &[]);
        assert_eq!(code, 0, "{out}");
        assert!(out.starts_with("Nothing to lock"), "{text:?}: {out}");
        assert_eq!(read(p, ".oughta/oughta.lock"), locked, "{text:?}");
    }
}

#[test]
fn spec_empty_spec_shows_nothing() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/README.md", "# The spec\n");
    write(p, "oughts/drafts/idea.txt", "later\n");
    assert_eq!(status_ok(p).trim(), "nothing to show");
    std::fs::remove_dir_all(p.join("oughts")).unwrap();
    assert_eq!(status_ok(p).trim(), "nothing to show");
}

#[test]
fn spec_other_files_ignored() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/notes.txt", "intent: [broken\n");
    write(p, "oughts/a.yaml.bak", "intent: [broken\n");
    write(p, "oughts/Drafts/Idea-1.md", "intent: [broken\n");
    write(p, "oughts/Drafts/deeper/x.json", "{}\n");
    write(p, "oughts/a.yaml", "intent: x\nwhen: always\n");
    let s = status_json(p);
    let mut names: Vec<&String> = s.keys().collect();
    names.sort();
    assert_eq!(names, ["<orphans>", "a"], "only a is an ought");
}

#[test]
fn spec_yaml_1_2_core_schema() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: yes\nb:\n  intent: no\n  when: on\nc:\n  intent: off\n  when: always\n  wip: True\nd:\n  intent: y\n  when: always\n  wip: FALSE\ne:\n  intent: n\n  when: always\n  wip: TRUE\nf:\n  intent: x\n  when: always\n  wip: False\n",
    );
    let s = status_json(p);
    assert_eq!(s["a"]["intent"], "yes");
    assert_eq!(s["b"]["intent"], "no");
    assert_eq!(s["b"]["when"], "on");
    assert_eq!(s["c"]["intent"], "off");
    for (name, drift) in [
        ("c", "WIP"),
        ("d", "MISSING"),
        ("e", "WIP"),
        ("f", "MISSING"),
    ] {
        assert_eq!(s[name]["drift"], drift, "{name}");
    }
}

#[test]
fn spec_wip_false_cant_undo_an_ancestor() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: x\nwip: true\nb:\n  intent: y\n  wip: false\n  c:\n    intent: z\n    when: always\n    wip: false\n";
    write(p, "oughts/a.yaml", spec);
    assert_eq!(drift_of(p, "c"), "WIP");
    write(p, "oughts/a.yaml", &spec.replace("wip: true\n", ""));
    assert_eq!(drift_of(p, "c"), "MISSING");
}

// --- spec_command_errors ---

#[test]
fn spec_e0102_unknown_target() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  when: always\n  wip: true\n",
    );
    for command in ["status", "run", "drill", "lock", "history"] {
        let (code, _, err) = run(p, &[command, "b", "nope"]);
        assert_eq!(code, 2, "{command}");
        assert_eq!(
            err.trim_end(),
            "E0102: `nope` is not an ought in the spec. Run `oughta status` to list the oughts",
            "{command}"
        );
        let (code, _, err) = run(p, &[command, "b"]);
        assert_ne!(code, 2, "{command}: a WIP ought is a valid target: {err}");
    }
}

#[test]
fn spec_targets_each_once_in_spec_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nzeta:\n  intent: z\n  when: always\nalpha:\n  intent: a\n  when: always\n",
    );
    for args in [
        &["run", "alpha", "zeta", "alpha"][..],
        &["run", "zeta", "top", "alpha"][..],
        &["drill", "alpha", "zeta", "alpha"][..],
        &["drill", "zeta", "top", "alpha"][..],
    ] {
        let (_, out, err) = run(p, args);
        let names: Vec<&str> = out
            .lines()
            .filter(|l| !l.starts_with(' '))
            .filter_map(|l| l.split_whitespace().find(|w| *w == "zeta" || *w == "alpha"))
            .collect();
        assert_eq!(names, ["zeta", "alpha"], "{args:?}\n{out}{err}");
    }
}

#[test]
fn spec_e0103_names_the_command() {
    let dir = common::project();
    let p = dir.path();
    for command in ["run", "drill", "lock", "init"] {
        let out = oughta(p)
            .env("OUGHTA_IS_RUNNING", p)
            .arg(command)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{command}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr).trim_end(),
            format!(
                "E0103: `oughta {command}` refuses to run inside a rig of the same project (OUGHTA_IS_RUNNING names this project). Load the rig with `load(\"rig:NAME\", ...)` instead"
            )
        );
    }
}

#[test]
fn spec_e0104_names_the_file() {
    // A spec file that can't be read: a link named like one, whose target is gone.
    let dir = common::project();
    let p = dir.path();
    std::fs::create_dir_all(p.join("oughts")).unwrap();
    let (link, gone) = (p.join("oughts").join("a.yaml"), p.join("gone"));
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&gone)
        .output()
        .is_ok_and(|o| o.status.success());
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&gone, &link).is_ok();
    assert!(made, "can't make a link");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{err}");
    let err = err.trim_end();
    assert!(err.starts_with("E0104: "), "{err}");
    let (path, message) = err[7..].rsplit_once(": ").unwrap();
    assert!(path.replace('\\', "/").ends_with("/oughts/a.yaml"), "{err}");
    assert!(message.contains("os error"), "the system's message: {err}");
}

#[test]
fn spec_e0105_unknown_topic() {
    let dir = tempfile::tempdir().unwrap();
    for topic in ["nope", "E9999", "guide/nope"] {
        let (code, out, err) = run(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "{topic}");
        assert!(out.is_empty(), "{topic}: {out}");
        assert_eq!(
            err.trim_end(),
            format!("E0105: unknown help topic `{topic}`. Run `oughta help` to list the topics")
        );
    }
}

#[test]
fn spec_e0106_names_the_status() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: x\nwhen: always\n");
    for (args, status) in [
        (&["run", "--drift", "BROKEN"][..], "BROKEN"),
        (&["run", "--drift", "MISSING,orphan"][..], "ORPHAN"),
        (&["drill", "--drift", "wip"][..], "WIP"),
    ] {
        let (code, out, err) = run(p, args);
        assert_eq!(code, 2, "{args:?}");
        assert!(!out.contains(" a "), "nothing runs: {out}");
        assert_eq!(
            err.trim_end(),
            format!(
                "E0106: --drift {status} is not allowed here: there's nothing valid to run. Allowed: MISSING, STALE, MODIFIED"
            )
        );
    }
}

// --- spec_lock_file ---

/// A project whose spec has these concrete oughts, each with a passing rig.
fn project_with(names: &[&str]) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: x\n");
    for name in names {
        spec.push_str(&format!(
            "{name}:\n  intent: The {name} thing.\n  when: always\n"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    write(p, "oughts/top.yaml", &spec);
    dir
}

#[test]
fn spec_lock_text_layout() {
    let dir = project_with(&[]);
    let p = dir.path();
    std::fs::remove_file(p.join("oughts/top.yaml")).unwrap();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(read(p, ".oughta/oughta.lock"), "version: 1\noughts: {}\n");

    let dir = project_with(&["zeta", "alpha", "a_b", "a1"]);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let text = read(p, ".oughta/oughta.lock");
    assert!(!text.contains('\r') && text.ends_with('\n'), "{text:?}");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["version: 1", "oughts:"]);
    let hash = |line: &str, field: &str| {
        let value = line
            .strip_prefix(&format!("    {field}: \""))
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or_else(|| panic!("{field}: {line}"));
        let hex = value.strip_prefix("sha256:").unwrap();
        assert!(
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{line}"
        );
    };
    let entries: Vec<&[&str]> = lines[2..].chunks(4).collect();
    assert_eq!(entries.len(), 4, "{text}");
    for (entry, name) in entries.iter().zip(["a1", "a_b", "alpha", "zeta"]) {
        assert_eq!(entry[0], format!("  {name}:"));
        hash(entry[1], "intent_hash");
        hash(entry[2], "when_hash");
        hash(entry[3], "rig_hash");
    }
    // Locking again with nothing changed leaves the same bytes.
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(read(p, ".oughta/oughta.lock"), text);
}

#[test]
fn spec_lock_missing_is_empty() {
    let dir = project_with(&["one"]);
    let p = dir.path();
    assert!(!p.join(".oughta/oughta.lock").exists());
    // None means no lock file at all.
    for text in [
        None,
        Some("version: 1\n"),
        Some("version: 1\noughts:\n"),
        Some("version: 1\noughts: {}\n"),
    ] {
        match text {
            Some(text) => {
                write(p, ".oughta/oughta.lock", text);
            }
            None => {
                let _ = std::fs::remove_file(p.join(".oughta/oughta.lock"));
            }
        }
        assert_eq!(drift_of(p, "one"), "MISSING", "{text:?}");
        // No command fails on it; lock comes last, as it writes the lock.
        for args in [
            &["status"][..],
            &["run"],
            &["drill"],
            &["history"],
            &["lock"],
        ] {
            let (code, out, err) = run(p, args);
            assert_ne!(code, 2, "{text:?} {args:?}: {out}{err}");
        }
    }
}

/// The stderr of `oughta status` with this lock text; it must exit 2.
fn lock_error(text: &str) -> String {
    let dir = project_with(&["one"]);
    let p = dir.path();
    write(p, ".oughta/oughta.lock", text);
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{text:?}: {err}");
    err.trim_end().to_string()
}

const ENTRY: &str = "  one:\n    intent_hash: \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n    when_hash: \"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n    rig_hash: \"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc\"\n";

#[test]
fn spec_lock_e0501_conflict() {
    let message = "E0501: .oughta/oughta.lock has merge-conflict markers. Resolve the conflict (keep either side), then run `oughta lock`";
    for marker in ["<<<<<<< HEAD", "=======", ">>>>>>> theirs"] {
        let text = format!("version: 1\noughts:\n{ENTRY}{marker}\n");
        assert_eq!(lock_error(&text), message, "{marker}");
    }
}

#[test]
fn spec_lock_e0502_damaged() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    let damaged = |text: &str| {
        let err = lock_error(text);
        assert!(
            err.starts_with("E0502: .oughta/oughta.lock is damaged: "),
            "{text:?}: {err}"
        );
        assert!(err.ends_with(fix), "{text:?}: {err}");
        err
    };
    let good = format!("version: 1\noughts:\n{ENTRY}");
    for text in [
        "version: [1\n".to_string(),
        "oughts: {}\n".to_string(),
        "version: 1\nversion: 1\noughts: {}\n".to_string(),
        "version: 1\noughts: {}\nmade_at: today\n".to_string(),
        format!("{good}    path: rigs/one\n"),
        good.replace("    rig_hash: \"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc\"\n", ""),
    ] {
        damaged(&text);
    }
    let err = damaged("version: 0\noughts: {}\n");
    assert!(err.contains("version 0 doesn't exist"), "{err}");
    for bad in [
        "sha256:CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC",
        "sha256:ccc",
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "sha1:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
    ] {
        let text = good.replace(
            "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            bad,
        );
        let err = damaged(&text);
        assert!(
            err.contains("`rig_hash` of `one` is not a sha256 hash"),
            "{err}"
        );
    }
}

#[test]
fn spec_lock_e0502_plain_messages() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    assert_eq!(
        lock_error("version: 1\nversion: 1\noughts: {}\n"),
        format!(
            "E0502: .oughta/oughta.lock is damaged: line 2: duplicate mapping key `version` is not allowed here. {fix}"
        )
    );
    let unknown = ENTRY.replace("    rig_hash", "    rig_hash_x");
    assert_eq!(
        lock_error(&format!("version: 1\noughts:\n{unknown}")),
        format!(
            "E0502: .oughta/oughta.lock is damaged: line 6: unknown field `rig_hash_x`, expected one of `intent_hash`, `when_hash`, `rig_hash`. {fix}"
        )
    );
    // A lock that isn't UTF-8 is damaged too, not a file oughta couldn't read.
    let dir = project_with(&["one"]);
    let p = dir.path();
    std::fs::write(
        p.join(".oughta/oughta.lock"),
        b"version: 1\noughts: {}\n\xff\n",
    )
    .unwrap();
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(
        err.trim_end(),
        format!("E0502: .oughta/oughta.lock is damaged: line 3: not UTF-8 text. {fix}")
    );
}

/// `err` is `before`, a line number, then `after`.
fn assert_at_a_line(err: &str, before: &str, after: &str) {
    let line = err
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
        .unwrap_or_else(|| panic!("want {before}LINE{after}: {err}"));
    assert!(
        !line.is_empty() && line.chars().all(|c| c.is_ascii_digit()),
        "{err}"
    );
}

#[test]
fn yaml_read_one_way() {
    // A second document, nesting past 64 levels and a file too large to read are worded the
    // same way in the spec, the lock and an audit log, never in the parser's own words.
    let several = "holds one YAML document; this one has several";
    let too_deep = "nested more than 64 levels deep";
    let too_large = "too large to read";
    let deep = format!("{}{}", "[".repeat(70), "]".repeat(70));
    // Maps of three fields under `key`, with far more aliases than anchors, as in a file built to
    // expand: 149 aliases of one anchor.
    let large = |key: &str| {
        let mut text =
            format!("{key}:\n  o0: {{ intent_hash: &a a, when_hash: *a, rig_hash: *a }}\n");
        for n in 1..50 {
            text.push_str(&format!(
                "  o{n}: {{ intent_hash: *a, when_hash: *a, rig_hash: *a }}\n"
            ));
        }
        text
    };
    let parser_words = ["limits", "breach", "budget", "multiple found", "Depth"];

    // The spec.
    for (text, message) in [
        (
            "intent: a\nwhen: always\n---\nintent: b\n".to_string(),
            format!("a spec file {several}"),
        ),
        (
            format!("intent: a\nwhen: always\nnotes: {deep}\n"),
            format!("{too_deep}; flatten it, or move child oughts into a directory of their own"),
        ),
        (
            format!("intent: a\nwhen: always\n{}", large("notes")),
            format!("{too_large}; split it into smaller files"),
        ),
    ] {
        assert_at_a_line(
            &file_error(&text),
            "E0301: oughts/a.yaml:",
            &format!(": {message}"),
        );
    }

    // The lock.
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    for (text, message) in [
        (
            "version: 1\noughts: {}\n---\nversion: 1\n".to_string(),
            format!("the lock {several}"),
        ),
        (
            format!("version: 1\n{}", large("oughts")),
            too_large.to_string(),
        ),
    ] {
        assert_at_a_line(
            &lock_error(&text),
            "E0502: .oughta/oughta.lock is damaged: line ",
            &format!(": {message}. {fix}"),
        );
    }
    // Nothing in a lock nests deep: a deep value is the wrong type before it's too deep.
    let err = lock_error(&format!("version: 1\noughts:\n  one: {deep}\n"));
    assert!(err.starts_with("E0502: "), "{err}");
    assert!(!parser_words.iter().any(|w| err.contains(w)), "{err}");

    // An audit log.
    const NAME: &str = "20261217T084700Z-k3f9.yaml";
    let log = "kind: formal\nscope: [billing]\ninitiated_by: ci\nagent: { model: m, harness: h }\nstarted_at: 2026-12-17T08:47:00Z\nended_at: 2026-12-17T09:12:41Z\nfinished: true\ncommit: null\nenvironment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }\nsummary: s\nfindings: []\n";
    let audit_error =
        |text: &str| status_error(&[(&format!(".oughta/audits/{NAME}"), text.as_bytes())]);
    let audit_fix = "Fix it; `oughta help audit` lists the fields";
    for (text, message) in [
        (
            format!("{log}oughts: {{}}\n---\n{log}oughts: {{}}\n"),
            format!("an audit log {several}"),
        ),
        (format!("{log}{}", large("oughts")), too_large.to_string()),
    ] {
        assert_at_a_line(
            &audit_error(&text),
            &format!("E0601: .oughta/audits/{NAME}:"),
            &format!(": not a valid audit log: {message}. {audit_fix}"),
        );
    }
    let err = audit_error(&format!("{log}oughts: {{}}\nnotes: {deep}\n"));
    assert!(err.starts_with("E0601: "), "{err}");
    assert!(!parser_words.iter().any(|w| err.contains(w)), "{err}");
}

#[test]
fn spec_lock_e0503_newer() {
    assert_eq!(
        lock_error("version: 2\noughts: {}\n"),
        "E0503: .oughta/oughta.lock has version 2, but this oughta reads versions up to 1. Install a newer oughta"
    );
    assert!(lock_error("version: 7\nfuture_field: x\n").starts_with("E0503: "));
    // Above what 32 bits hold: still newer, not damaged.
    assert_eq!(
        lock_error("version: 4294967296\n"),
        "E0503: .oughta/oughta.lock has version 4294967296, but this oughta reads versions up to 1. Install a newer oughta"
    );
}

#[test]
fn lock_entry_names_checked() {
    // An entry named `../shared` would make `oughta lock` delete `.oughta/shared/` as an orphan.
    for name in ["../shared", "Shared", "a/b", ""] {
        let dir = project_with(&["one"]);
        let p = dir.path();
        write(p, ".oughta/shared/keep.star", "KEEP = 1\n");
        let entry = ENTRY.replace("  one:", &format!("  \"{name}\":"));
        let text = format!("version: 1\noughts:\n{entry}");
        write(p, ".oughta/oughta.lock", &text);
        let expected = format!(
            "E0502: .oughta/oughta.lock is damaged: `{name}` is not a valid ought name. It's written only by oughta: restore it from version control, then run `oughta lock`"
        );
        let (code, _, err) = run(p, &["status"]);
        assert_eq!((code, err.trim_end()), (2, expected.as_str()), "{name:?}");
        let (code, out) = lock(p, &[]);
        assert_eq!((code, out.trim_end()), (2, expected.as_str()), "{name:?}");
        assert!(p.join(".oughta/shared/keep.star").is_file(), "{name:?}");
        assert_eq!(read(p, ".oughta/oughta.lock"), text, "{name:?}");
    }
}

#[test]
fn spec_lock_written_atomically() {
    let dir = project_with(&["one"]);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert!(
        !p.join(".oughta/oughta.lock.tmp").exists(),
        "no temporary file left"
    );
    let before = read(p, ".oughta/oughta.lock");
    // The temporary file can't be written: the lock stays as it was.
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: Changed.\n  when: always\n",
    );
    std::fs::create_dir(p.join(".oughta/oughta.lock.tmp")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("E0104: ") && out.contains("oughta.lock.tmp"),
        "{out}"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}

// --- spec_hashing ---

const ALWAYS_HASH: &str = "sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd";

/// The value of `field` in the lock entry of `name`.
fn locked(p: &Path, name: &str, field: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    text[start + 1..]
        .lines()
        .skip(1)
        .take(3)
        .find(|l| l.trim_start().starts_with(&format!("{field}:")))
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap()
        .to_string()
}

#[test]
fn spec_prose_hash_golden() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: >\n    Café   au\n    lait.\n  when: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(locked(p, "one", "when_hash"), ALWAYS_HASH);
    assert_eq!(
        locked(p, "one", "intent_hash"),
        sha256("Café au lait.".as_bytes())
    );
}

/// The hash of the files under these `.oughta/` folders, as `rig_hash` encodes them.
fn encoded_hash(p: &Path, groups: &[&str]) -> String {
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
        files.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        for rel in files {
            let raw = std::fs::read(base.join(&rel)).unwrap();
            let mut content = Vec::new();
            for (i, &b) in raw.iter().enumerate() {
                if !(b == b'\r' && raw.get(i + 1) == Some(&b'\n')) {
                    content.push(b);
                }
            }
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
fn spec_rig_hash_file_encoding() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nenc:\n  intent: E.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/enc/rig.star",
        &PASSING_RIG.replace('\n', "\r\n"),
    );
    write(p, ".oughta/rigs/enc/B.txt", "lone\rcarriage return\r\n");
    write(p, ".oughta/rigs/enc/a.txt", "a\n");
    write(p, ".oughta/rigs/enc/a_/z.txt", "z\r\n\r\n");
    write(p, ".oughta/shared/Z.star", "Z = 1\r\n");
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(
        locked(p, "enc", "rig_hash"),
        encoded_hash(p, &["shared", "rigs/enc"])
    );
    // A lone CR is content: turning it into LF changes the hash.
    write(p, ".oughta/rigs/enc/B.txt", "lone\ncarriage return\r\n");
    assert_eq!(drift_of(p, "enc"), "MODIFIED");
}

#[test]
fn spec_gitignore_negation_follows_git() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nx:\n  intent: X.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(
        p,
        ".gitignore",
        ".oughta/rigs/x/*.tmp\n.oughta/rigs/x/scratch/\n",
    );
    write(
        p,
        ".oughta/rigs/x/.gitignore",
        "!keep.tmp\n!scratch/kept.txt\n",
    );
    write(p, ".oughta/rigs/x/keep.tmp", "1\n");
    assert_eq!(lock(p, &[]).0, 0);
    // Re-included by the deeper .gitignore: counts.
    write(p, ".oughta/rigs/x/keep.tmp", "2\n");
    assert_eq!(drift_of(p, "x"), "MODIFIED");
    write(p, ".oughta/rigs/x/keep.tmp", "1\n");
    assert_eq!(drift_of(p, "x"), "OK");
    // Still ignored by the root .gitignore.
    write(p, ".oughta/rigs/x/other.tmp", "x\n");
    assert_eq!(drift_of(p, "x"), "OK");
    // Inside an ignored directory: no pattern brings it back.
    write(p, ".oughta/rigs/x/scratch/kept.txt", "x\n");
    assert_eq!(drift_of(p, "x"), "OK");
}

// --- spec_project ---

#[test]
fn spec_root_needs_a_dot_oughta_directory() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: x\nwhen: always\n");
    write(p, "inner/.oughta", "not a directory\n");
    let out = status_ok(&p.join("inner"));
    assert!(out.contains(" a "), "{out}");
    let lone = tempfile::tempdir().unwrap();
    write(lone.path(), ".oughta", "not a directory\n");
    let (code, _, err) = run(lone.path(), &["status"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("E0101: "), "{err}");
}
