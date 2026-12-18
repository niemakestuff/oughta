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
    let err = status_error(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  when: always\nb:\n  intent: z\n  when: always\n",
    )]);
    assert!(err.starts_with("E0301: oughts/a.yaml:"), "{err}");
}

#[test]
fn duplicate_names_across_files_and_directories() {
    let err = status_error(&[
        (
            "oughts/machines.yaml",
            "intent: x\nm:\n  intent: y\n  when: always\n",
        ),
        (
            "oughts/machines/b.yaml",
            "intent: x\nn:\n  intent: y\n  when: always\n",
        ),
    ]);
    assert!(
        err.starts_with("E0312: ought name `machines` is used twice"),
        "{err}"
    );
    let err = status_error(&[
        (
            "oughts/a.yaml",
            "intent: x\nsame:\n  intent: y\n  when: always\n",
        ),
        (
            "oughts/b.yaml",
            "intent: x\nsame:\n  intent: y\n  when: always\n",
        ),
    ]);
    assert!(
        err.contains("oughts/a.yaml:2") && err.contains("oughts/b.yaml:2"),
        "{err}"
    );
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
    for name in [
        "app",
        "architecture",
        "domain_has_no_framework_imports",
        "no_secrets_in_repo",
        "behavior",
        "api_unit_tests",
        "login_rate_limited",
        "billing",
        "refund_window",
        "export_csv",
        "infra",
        "servers",
        "backups_fresh",
        "disk_has_room",
        "tls_cert_valid",
        "home",
        "greenhouse",
        "greenhouse_humidity",
        "greenhouse_not_freezing",
        "meta",
        "every_probe_can_fail",
        "nothing_rots",
    ] {
        assert!(
            text.lines()
                .any(|l| l.split_whitespace().any(|w| w == name)),
            "{name} missing:\n{text}"
        );
    }
}
