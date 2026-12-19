//! The spec as a tree of oughts, and the reference example (sections 3.1 and 3.4).

mod common;

use std::path::{Path, PathBuf};

use common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use serde_json::Value;

/// Runs `oughta status` on a fresh project with these spec files; returns (exit code, stderr).
fn status_with(files: &[(&str, &str)]) -> (i32, String) {
    let dir = common::project();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    let out = oughta(dir.path()).arg("status").output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn rejected(files: &[(&str, &str)], code: &str) -> String {
    let (exit, err) = status_with(files);
    assert_eq!(exit, 2, "{files:?}: expected {code}, got exit {exit}");
    assert!(
        err.starts_with(code),
        "{files:?}: expected {code}, got {err}"
    );
    err
}

fn accepted(files: &[(&str, &str)]) {
    let (exit, err) = status_with(files);
    assert_eq!(exit, 0, "{files:?}: {err}");
}

/// `oughta status --format json` entries, in output order.
fn entries(p: &Path, args: &[&str]) -> Vec<Value> {
    let out = oughta(p)
        .arg("status")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    v["oughts"].as_array().unwrap().clone()
}

#[test]
fn files_and_directories_are_oughts() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/code.yaml", "intent: Code.\nwhen: always\n");
    write(
        p,
        "oughts/machines/backups.yaml",
        "intent: Backups.\nnightly:\n  intent: Nightly.\n  deep:\n    intent: Deep.\n    deeper:\n      intent: Deeper.\n      when: always\n",
    );
    let s = status_json(p);
    let check = |name: &str, kind: &str, parent: Value, intent: &str| {
        assert_eq!(s[name]["kind"], kind, "{name}");
        assert_eq!(s[name]["parent"], parent, "{name}");
        assert_eq!(s[name]["intent"], intent, "{name}");
    };
    check("code", "concrete", Value::Null, "Code.");
    check("machines", "abstract", Value::Null, "");
    check("backups", "abstract", "machines".into(), "Backups.");
    check("nightly", "abstract", "backups".into(), "Nightly.");
    check("deep", "abstract", "nightly".into(), "Deep.");
    check("deeper", "concrete", "deep".into(), "Deeper.");
    assert!(!s.contains_key("oughts"), "the root isn't an ought");
    assert_eq!(s.len(), 7, "six oughts and the orphan list: {s:?}");
}

#[test]
fn concrete_has_when_abstract_has_children() {
    let err = rejected(
        &[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  when: always\n  c:\n    intent: z\n    when: always\n",
        )],
        "E0306",
    );
    assert!(
        err.contains("oughts/a.yaml:2") && err.contains("`b`"),
        "{err}"
    );
    let err = rejected(
        &[(
            "oughts/a.yaml",
            "intent: x\nb:\n  intent: y\n  when: always\nchild_1:\n  intent: z\n",
        )],
        "E0308",
    );
    assert!(
        err.contains("oughts/a.yaml:5") && err.contains("`child_1`"),
        "{err}"
    );
    rejected(&[("oughts/a.yaml", "intent: x\n")], "E0308");
    accepted(&[(
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  c:\n    intent: z\n    when: always\n",
    )]);
}

#[test]
fn only_yaml_files_are_read() {
    let err = rejected(&[("oughts/a.yml", "intent: x\nwhen: always\n")], "E0302");
    assert!(err.contains("rename this file to `.yaml`"), "{err}");
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/README.md", "# notes");
    write(p, "oughts/notes.txt", "intent: [broken");
    write(p, "oughts/drafts/idea.txt", "x");
    write(p, "oughts/a.yaml", "intent: x\nwhen: always\n");
    let s = status_json(p);
    assert!(s.contains_key("a"), "{s:?}");
    assert!(
        !s.contains_key("drafts"),
        "a directory with no .yaml is ignored"
    );
    // An empty or missing oughts/ is a valid, empty spec.
    let dir = common::project();
    let p = dir.path();
    assert_eq!(status_json(p).len(), 1);
    std::fs::remove_dir(p.join("oughts")).unwrap();
    assert_eq!(status_json(p).len(), 1);
}

#[test]
fn names_are_safe_rig_folders() {
    let key = |name: &str| format!("intent: x\n{name}:\n  intent: y\n  when: always\n");
    for bad in ["Upper", "a-b", "a.b", "é"] {
        rejected(&[("oughts/a.yaml", &key(bad))], "E0310");
    }
    rejected(&[("oughts/Big.yaml", "intent: x\nwhen: always\n")], "E0310");
    let mut reserved: Vec<String> = ["con", "prn", "aux", "nul"].map(String::from).to_vec();
    for n in 1..=9 {
        reserved.push(format!("com{n}"));
        reserved.push(format!("lpt{n}"));
    }
    for name in &reserved {
        rejected(&[("oughts/a.yaml", &key(name))], "E0311");
        rejected(
            &[(&format!("oughts/{name}.yaml"), "intent: x\nwhen: always\n")],
            "E0311",
        );
    }
    // Windows can't create a directory with a reserved name.
    #[cfg(unix)]
    for name in &reserved {
        rejected(
            &[(
                &format!("oughts/{name}/a.yaml"),
                "intent: x\nwhen: always\n",
            )],
            "E0311",
        );
    }
    for field in ["intent", "when", "wip"] {
        rejected(
            &[(&format!("oughts/{field}.yaml"), "intent: x\nwhen: always\n")],
            "E0311",
        );
        rejected(
            &[(
                &format!("oughts/{field}/a.yaml"),
                "intent: x\nwhen: always\n",
            )],
            "E0311",
        );
    }
    // YAML reads `null` as no value, so it can't be a key, in the spec or in the lock.
    rejected(&[("oughts/a.yaml", &key("null"))], "E0301");
    for files in [
        [("oughts/null.yaml", "intent: x\nwhen: always\n")],
        [("oughts/null/a.yaml", "intent: x\nwhen: always\n")],
    ] {
        let err = rejected(&files, "E0311");
        assert!(err.contains("YAML reads it as no value"), "{err}");
    }
    accepted(&[("oughts/a.yaml", &key("com0_lpt10_x9"))]);
    accepted(&[("oughts/a.yaml", &key("nulls"))]);
    // No file system has folder names over 255 characters, so no rig could be built for one.
    accepted(&[("oughts/a.yaml", &key(&"a".repeat(255)))]);
    let err = rejected(&[("oughts/a.yaml", &key(&"a".repeat(256)))], "E0311");
    assert!(
        err.starts_with(&format!(
            "E0311: oughts/a.yaml:2: `{}` can't be an ought name: it's longer than 255 characters, and every name becomes a rig folder",
            "a".repeat(256)
        )),
        "{err}"
    );
}

#[test]
fn field_values_checked() {
    for (text, code) in [
        ("when: always\n", "E0304"),
        ("intent: ''\nwhen: always\n", "E0304"),
        ("intent: '  '\nwhen: always\n", "E0304"),
        ("intent: 5\nwhen: always\n", "E0304"),
        ("intent: [x]\nwhen: always\n", "E0304"),
        ("intent: x\nwhen: ''\n", "E0305"),
        ("intent: x\nwhen: 5\n", "E0305"),
        ("intent: x\nwhen: true\n", "E0305"),
        ("intent: x\nwhen: always\nwip: yes\n", "E0307"),
        ("intent: x\nwhen: always\nwip: 'true'\n", "E0307"),
        ("intent: x\nwhen: always\nwip: 1\n", "E0307"),
        ("", "E0309"),
        ("# only a comment\n", "E0309"),
    ] {
        rejected(&[("oughts/a.yaml", text)], code);
    }
    for spelling in ["Always", "ALWAYS"] {
        let err = rejected(
            &[("oughts/a.yaml", &format!("intent: x\nwhen: {spelling}\n"))],
            "E0305",
        );
        assert!(err.contains("write `always` exactly"), "{err}");
    }
    // `always` is compared after normalization.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nwhen: >\n  always\n\nwip: false\n",
    );
    let s = status_json(p);
    assert_eq!(s["a"]["when"], "always");
    assert_eq!(s["a"]["needs"], serde_json::json!(["probe"]));
}

#[test]
fn identity_is_the_name() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  when: always\nkeep:\n  intent: Kept.\n  when: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/keep/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").assert().success();
    let lock_before = read(p, ".oughta/oughta.lock");
    let history = ".oughta/rigs/one/state/history.jsonl";
    assert_eq!(read(p, history).lines().count(), 1);
    // Move `one` into another directory, as a file ought under a new parent.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nkeep:\n  intent: Kept.\n  when: always\n",
    );
    write(
        p,
        "oughts/elsewhere/group.yaml",
        "intent: Group.\none:\n  intent: >\n    First\n    thing.\n  when: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["one"]["parent"], "group");
    assert_eq!(s["one"]["drift"], "OK");
    assert_eq!(s["one"]["verdict"], "PASS", "its last reading still counts");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("No requirement changes"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), lock_before);
    oughta(p).arg("run").assert().success();
    assert_eq!(read(p, history).lines().count(), 2, "history continues");
}

#[test]
fn output_in_tree_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/d.yaml",
        "intent: D.\nzeta:\n  intent: Z.\n  when: always\nalpha:\n  intent: A.\n  when: always\n",
    );
    write(p, "oughts/b.yaml", "intent: B.\nwhen: always\n");
    write(p, "oughts/a/z.yaml", "intent: Z.\nwhen: always\n");
    write(p, "oughts/a/c.yaml", "intent: C.\nwhen: always\n");
    let names: Vec<String> = entries(p, &[])
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["a", "c", "z", "b", "d", "zeta", "alpha"]);
    let out = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let at = |name: &str| {
        text.lines()
            .position(|l| l.split_whitespace().any(|w| w == name))
            .unwrap()
    };
    assert!(
        at("a") < at("c") && at("c") < at("z") && at("z") < at("b"),
        "{text}"
    );
    assert!(at("d") < at("zeta") && at("zeta") < at("alpha"), "{text}");
}

/// A rig that returns `verdict` (a Starlark expression), with no cue.
fn verdict_rig(verdict: &str) -> String {
    format!(
        "def probe(ctx: Context) -> Verdict:\n    return {verdict}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    )
}

#[test]
fn abstract_verdict_order() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: All.\n");
    let groups: [(&str, &[&str]); 5] = [
        ("g_fail", &["p1", "f1", "e1", "u1"]),
        ("g_error", &["p2", "e2", "u2"]),
        ("g_unknown", &["p3", "u3"]),
        ("g_pass", &["p4"]),
        ("g_wip", &["p5", "w5"]),
    ];
    for (group, children) in groups {
        spec.push_str(&format!("{group}:\n  intent: {group}.\n"));
        for child in children {
            spec.push_str(&format!(
                "  {child}:\n    intent: {child}.\n    when: always\n"
            ));
            let verdict = match &child[..1] {
                "f" => "Verdict.Fail(\"no\")",
                "e" => "fail(\"crash\")",
                "u" => "Verdict.Unknown(\"unsure\")",
                _ => "Verdict.Pass",
            };
            write(
                p,
                &format!(".oughta/rigs/{child}/rig.star"),
                &verdict_rig(verdict),
            );
        }
    }
    write(p, "oughts/all.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    // w5 becomes WIP but keeps its lock entry until `oughta lock`.
    write(
        p,
        "oughts/all.yaml",
        &spec.replace("intent: w5.\n", "intent: w5.\n    wip: true\n"),
    );
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    // run reports concrete oughts only: derived verdicts are never counted.
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    for row in v["oughts"].as_array().unwrap() {
        assert!(!row["name"].as_str().unwrap().starts_with("g_"), "{row}");
    }
    let s = status_json(p);
    assert_eq!(s["e1"]["verdict"], "ERROR");
    for (group, expected) in [
        ("g_fail", "FAIL"),
        ("g_error", "ERROR"),
        ("g_unknown", "UNKNOWN"),
        ("g_pass", "PASS"),
        ("g_wip", "UNKNOWN"),
        ("all", "FAIL"),
    ] {
        assert_eq!(s[group]["verdict"], expected, "{group}");
    }
    // Once unlocked, the WIP ought no longer counts.
    assert_eq!(lock(p, &["w5"]).0, 0);
    assert_eq!(status_json(p)["g_wip"]["verdict"], "PASS");
    // A passing ought whose rig drifted counts as UNKNOWN.
    write(
        p,
        ".oughta/rigs/p4/rig.star",
        &format!(
            "{}# edited
",
            verdict_rig("Verdict.Pass")
        ),
    );
    assert_eq!(status_json(p)["g_pass"]["verdict"], "UNKNOWN");
}

#[test]
fn help_spec_teaches_checkable_intents() {
    let out = oughta(Path::new(env!("CARGO_MANIFEST_DIR")))
        .args(["help", "spec"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for phrase in [
        "Break it into children",
        "measurable stand-in",
        "Have a person judge it",
        "pinned AI model",
        "`UNKNOWN` when unsure",
        "it's a value",
        "design note",
        "how would we know, afterwards, that the workflow was followed?",
        "check the results of the steps, not the steps",
    ] {
        assert!(
            text.contains(phrase),
            "`{phrase}` missing from oughta help spec"
        );
    }
    // The four ways come in order, then the fallback.
    let at = |phrase: &str| text.find(phrase).unwrap();
    let order = [
        "Break it into children",
        "measurable stand-in",
        "Have a person judge it",
        "pinned AI model",
        "`UNKNOWN` when unsure",
        "it's a value",
        "design note",
    ];
    for pair in order.windows(2) {
        assert!(
            at(pair[0]) < at(pair[1]),
            "`{}` comes before `{}`",
            pair[0],
            pair[1]
        );
    }
}

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/reference")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

#[test]
fn reference_example_shape() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    copy_dir(&reference(), p);
    let s = status_json(p);
    let tree = [
        ("app", "abstract", None),
        ("architecture", "abstract", Some("app")),
        (
            "domain_has_no_framework_imports",
            "concrete",
            Some("architecture"),
        ),
        ("no_secrets_in_repo", "concrete", Some("architecture")),
        ("behavior", "abstract", Some("app")),
        ("api_unit_tests", "concrete", Some("behavior")),
        ("login_rate_limited", "concrete", Some("behavior")),
        ("billing", "abstract", Some("behavior")),
        ("refund_window", "concrete", Some("billing")),
        ("export_csv", "concrete", Some("billing")),
        ("infra", "abstract", None),
        ("servers", "abstract", Some("infra")),
        ("backups_fresh", "concrete", Some("servers")),
        ("disk_has_room", "concrete", Some("servers")),
        ("tls_cert_valid", "concrete", Some("servers")),
        ("home", "abstract", None),
        ("greenhouse", "abstract", Some("home")),
        ("greenhouse_humidity", "concrete", Some("greenhouse")),
        ("greenhouse_not_freezing", "concrete", Some("greenhouse")),
        ("meta", "abstract", None),
        ("every_probe_can_fail", "concrete", Some("meta")),
        ("nothing_rots", "concrete", Some("meta")),
    ];
    assert_eq!(s.len(), tree.len() + 1, "{s:?}");
    for (name, kind, parent) in tree {
        assert_eq!(s[name]["kind"], kind, "{name}");
        assert_eq!(
            s[name]["parent"],
            parent.map_or(Value::Null, Value::from),
            "{name}"
        );
    }
    assert_eq!(s["api_unit_tests"]["when"], "always");
    assert_eq!(s["api_unit_tests"]["needs"], serde_json::json!(["probe"]));
    assert_eq!(s["export_csv"]["drift"], "WIP");
    assert!(
        s["export_csv"].get("needs").is_none(),
        "WIP oughts get no needs"
    );
    // `oughta run app` selects every concrete ought under app/ (WIP ones aren't read).
    let out = oughta(p)
        .args(["run", "app", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let mut names: Vec<&str> = v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "api_unit_tests",
            "domain_has_no_framework_imports",
            "login_rate_limited",
            "no_secrets_in_repo",
            "refund_window"
        ]
    );
    // billing's derived verdict leaves the WIP export_csv out.
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &["refund_window"]).0, 0);
    oughta(p).args(["run", "billing"]).assert().success();
    let billing = entries(p, &["billing"]);
    assert_eq!(billing[0]["name"], "billing");
    assert_eq!(billing[0]["verdict"], "PASS", "{billing:?}");
    assert_eq!(drift_of(p, "export_csv"), "WIP");
}

/// name → (intent, when, wip) for every ought in a parsed spec file, the file itself as "".
fn flatten(name: &str, value: &Value, out: &mut Vec<(String, String, String, String)>) {
    let text = |key: &str| {
        value[key]
            .as_str()
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };
    out.push((
        name.to_string(),
        text("intent"),
        text("when"),
        value["wip"].to_string(),
    ));
    for (key, child) in value.as_object().unwrap() {
        if child.is_object() {
            flatten(key, child, out);
        }
    }
}

fn parse(text: &str) -> Vec<(String, String, String, String)> {
    let value: Value = serde_saphyr::from_str(text).unwrap();
    let mut out = Vec::new();
    flatten("", &value, &mut out);
    out
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

#[test]
fn docs_show_the_reference_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut docs = vec![root.join("README.md")];
    markdown_files(&root.join("docs"), &mut docs);
    // Cookbook recipes are projects of their own.
    docs.retain(|d| !d.starts_with(root.join("docs/cookbook")));
    let mut shown = 0;
    for doc in docs {
        let text = std::fs::read_to_string(&doc).unwrap().replace("\r\n", "\n");
        for block in text.split("```yaml\n").skip(1) {
            let block = block.split("```").next().unwrap();
            let Some(path) = block
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("# oughts/"))
            else {
                continue;
            };
            let file = reference().join("oughts").join(path.trim());
            if !file.is_file() {
                continue;
            }
            shown += 1;
            let example = parse(&std::fs::read_to_string(&file).unwrap());
            for ought in parse(block) {
                if ought.0.is_empty() && ought.1.is_empty() {
                    continue;
                }
                assert!(
                    example.contains(&ought),
                    "{} shows `{}` from oughts/{path} differently from examples/reference: {ought:?}",
                    doc.display(),
                    if ought.0.is_empty() {
                        "the file's intent"
                    } else {
                        &ought.0
                    },
                );
            }
        }
    }
    assert!(shown > 0, "no doc shows a file of the reference example");
}
