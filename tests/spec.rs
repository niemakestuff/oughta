mod common;

use common::{oughta, write};
use predicates::str::contains;

/// Runs `oughta status` on a project whose spec has these files; returns stderr.
fn status_error(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(2),
        "stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stderr).unwrap()
}

fn status_ok(files: &[(&str, &str)]) -> String {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn typo_in_a_field_is_an_error_with_file_and_line() {
    let err = status_error(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  wehn: always\n",
    )]);
    assert!(
        err.starts_with("E0303: oughts/a.yaml:4: `wehn` is not a field"),
        "{err}"
    );
}

#[test]
fn duplicate_keys_are_rejected_with_a_line() {
    // A key repeated in one map is invalid YAML, reported at its second use.
    let err = status_error(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  when: always\nb:\n  intent: z\n  when: always\n",
    )]);
    assert!(
        err.starts_with("E0301: oughts/a.yaml:5: invalid YAML"),
        "{err}"
    );
}

#[test]
fn duplicate_names_across_files_and_directories() {
    const ABSTRACT: &str = "intent: x\nm:\n  intent: y\n  when: always\n";
    const CONCRETE: &str = "intent: x\nwhen: always\n";
    const KEY: &str = "intent: x\nsame:\n  intent: y\n  when: always\n";
    // Every pair of places a name can be used twice, and the two locations named.
    for (files, name, first, second) in [
        (
            &[
                ("oughts/machines.yaml", ABSTRACT),
                ("oughts/machines/b.yaml", ABSTRACT),
            ][..],
            "machines",
            "oughts/machines/",
            "oughts/machines.yaml",
        ),
        (
            &[
                ("oughts/a/same.yaml", CONCRETE),
                ("oughts/b/same.yaml", CONCRETE),
            ],
            "same",
            "oughts/a/same.yaml",
            "oughts/b/same.yaml",
        ),
        (
            &[
                ("oughts/a/same/x.yaml", CONCRETE),
                ("oughts/b/same/y.yaml", CONCRETE),
            ],
            "same",
            "oughts/a/same/",
            "oughts/b/same/",
        ),
        (
            &[("oughts/a.yaml", KEY), ("oughts/b.yaml", KEY)],
            "same",
            "oughts/a.yaml:2",
            "oughts/b.yaml:2",
        ),
        (
            &[("oughts/a.yaml", KEY), ("oughts/d/same.yaml", CONCRETE)],
            "same",
            "oughts/a.yaml:2",
            "oughts/d/same.yaml",
        ),
    ] {
        let err = status_error(files);
        assert!(
            err.starts_with(&format!(
                "E0312: ought name `{name}` is used twice: at {first} and at {second}. "
            )),
            "{err}"
        );
    }
}

#[test]
fn every_spec_rule_has_its_error() {
    let cases: &[(&str, &str, &str)] = &[
        ("oughts/a.yml", "intent: x\n", "E0302"),
        ("oughts/a.yaml", "when: always\n", "E0304"),
        ("oughts/a.yaml", "intent: ''\nwhen: always\n", "E0304"),
        ("oughts/a.yaml", "intent: x\nwhen: 5\n", "E0305"),
        ("oughts/a.yaml", "intent: x\nwhen: Always\n", "E0305"),
        (
            "oughts/a.yaml",
            "intent: x\nwhen: always\nb:\n  intent: y\n  when: always\n",
            "E0306",
        ),
        (
            "oughts/a.yaml",
            "intent: x\nwhen: always\nwip: yes\n",
            "E0307",
        ),
        ("oughts/a.yaml", "intent: x\n", "E0308"),
        (
            "oughts/a.yaml",
            "intent: x\nchild_1:\n  intent: y\n",
            "E0308",
        ),
        ("oughts/a.yaml", "# nothing\n", "E0309"),
        ("oughts/A.yaml", "intent: x\nwhen: always\n", "E0310"),
        (
            "oughts/a.yaml",
            "intent: x\nBad-Name:\n  intent: y\n  when: always\n",
            "E0310",
        ),
        ("oughts/con.yaml", "intent: x\nwhen: always\n", "E0311"),
        (
            "oughts/a.yaml",
            "intent: x\nlpt3:\n  intent: y\n  when: always\n",
            "E0311",
        ),
        ("oughts/intent.yaml", "intent: x\nwhen: always\n", "E0311"),
        ("oughts/a.yaml", "- x\n", "E0313"),
        ("oughts/a.yaml", "intent: [x\n", "E0301"),
    ];
    for (path, text, code) in cases {
        let err = status_error(&[(path, text)]);
        assert!(
            err.starts_with(code),
            "{path} {text:?}: expected {code}, got {err}"
        );
    }
}

#[test]
fn readmes_and_empty_directories_are_ignored() {
    let out = status_ok(&[
        ("oughts/README.md", "# notes"),
        ("oughts/empty/notes.txt", "x"),
        ("oughts/a.yaml", "intent: x\nwhen: always\n"),
    ]);
    assert!(out.contains(" a ") && !out.contains("empty"), "{out}");
}

#[test]
fn empty_or_missing_spec_is_valid() {
    let dir = common::project();
    std::fs::remove_dir(dir.path().join("oughts")).unwrap();
    oughta(dir.path())
        .arg("status")
        .assert()
        .success()
        .stdout(contains("nothing to show"));
}

#[test]
fn yaml_1_2_booleans_and_wip_propagation() {
    let out = status_ok(&[(
        "oughts/a.yaml",
        "intent: NO\nb:\n  intent: y\n  wip: true\n  c:\n    intent: z\n    when: always\nd:\n  intent: w\n  when: always\n  wip: true\n",
    )]);
    assert!(
        out.contains("c  (via b)") || out.contains("c (via b)"),
        "{out}"
    );
    assert!(out.contains("- WIP      a"), "{out}");
}

#[test]
fn unknown_target_exits_2() {
    // A locked, passing ought next to the typo: every command that takes targets refuses the
    // whole command, so nothing runs and nothing is written.
    let dir = common::setup("always", common::PASSING_RIG);
    let p = dir.path();
    let lock_before = common::read(p, ".oughta/oughta.lock");
    for command in ["run", "drill", "lock", "history", "status"] {
        let (code, out, err) = common::output(p, &[command, "x", "nope"]);
        assert_eq!(code, 2, "{command}: {out}{err}");
        assert!(err.contains("E0102"), "{command}: {err}");
        assert!(out.is_empty(), "{command} printed: {out}");
    }
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_before);
    let state = p.join(".oughta/rigs/x/state");
    let written = std::fs::read_dir(&state).map(|d| d.count()).unwrap_or(0);
    assert_eq!(written, 0, "a reading was written to {}", state.display());
}

#[test]
fn reference_example_loads_and_lists_every_ought() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/reference");
    let out = oughta(&root).arg("status").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    // Every ought in the example's files: its directories, its files and each key whose value is
    // a map (a key alone on its line), so an ought added to the example is expected too.
    fn oughts_in(dir: &std::path::Path, names: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
            if path.is_dir() {
                names.push(stem);
                oughts_in(&path, names);
            } else if path.extension().is_some_and(|e| e == "yaml") {
                names.push(stem);
                for line in std::fs::read_to_string(&path).unwrap().lines() {
                    if let Some(key) = line.trim().strip_suffix(':')
                        && !key.is_empty()
                        && key
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                    {
                        names.push(key.to_string());
                    }
                }
            }
        }
    }
    let mut expected = Vec::new();
    oughts_in(&root.join("oughts"), &mut expected);
    expected.sort();
    let mut shown: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap().to_string())
        .collect();
    shown.sort();
    assert_eq!(shown, expected, "{text}");
}
