//! The agent workflow: what `oughta status --format json` gives an agent, what `oughta lock`
//! tells it to relay, and the rules the tool enforces.

mod common;

use common::{PASSING_RIG, lock, oughta, read, write};
use serde_json::{Value, json};
use std::path::Path;

const SPEC: &str = "intent: top\none:\n  intent: First thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with two concrete oughts under `top`, both with rigs, locked.
fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta status ARGS --format json`, parsed whole.
fn status(p: &Path, args: &[&str]) -> Value {
    let out = oughta(p)
        .arg("status")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

fn entry(doc: &Value, name: &str) -> Value {
    doc["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == name)
        .unwrap_or_else(|| panic!("no {name} in {doc}"))
        .clone()
}

fn keys(e: &Value) -> Vec<String> {
    e.as_object().unwrap().keys().cloned().collect()
}

#[test]
fn status_json_top_level() {
    let dir = locked_project();
    let p = dir.path();
    write(p, ".oughta/rigs/stray/rig.star", PASSING_RIG);
    let doc = status(p, &[]);
    assert_eq!(keys(&doc), ["oughts", "orphans"]);
    assert_eq!(doc["orphans"], json!(["stray"]));
    assert_eq!(status(p, &["top"])["orphans"], json!([]), "targets given");
    assert_eq!(status(p, &["one"])["orphans"], json!([]), "targets given");
}

#[test]
fn status_json_flat_tree_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\nb:\n  intent: B.\n  c:\n    intent: C.\n    when: always\nd:\n  intent: D.\n  when: always\n",
    );
    write(p, "oughts/e/f.yaml", "intent: F.\nwhen: always\n");
    let doc = status(p, &[]);
    let list = doc["oughts"].as_array().unwrap();
    let names: Vec<&str> = list.iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["a", "b", "c", "d", "e", "f"]);
    let parents: Vec<Value> = list.iter().map(|e| e["parent"].clone()).collect();
    assert_eq!(
        parents,
        [
            json!(null),
            json!("a"),
            json!("b"),
            json!("a"),
            json!(null),
            json!("e")
        ]
    );
    for e in list {
        assert!(e["oughts"].is_null(), "flat, no nesting: {e}");
        assert!(e["kind"] == "concrete" || e["kind"] == "abstract", "{e}");
        assert_eq!(keys(e)[..3], ["name", "kind", "parent"], "{e}");
    }
}

#[test]
fn status_json_concrete_fields() {
    let dir = locked_project();
    let p = dir.path();
    let base = [
        "name", "kind", "parent", "drift", "verdict", "intent", "when",
    ];
    let ok = entry(&status(p, &[]), "one");
    assert_eq!(keys(&ok), base);
    // MISSING and STALE add needs and rig_exists; MODIFIED and BROKEN only rig_exists; WIP neither.
    let spec = format!(
        "{}three:\n  intent: Third thing.\n  when: always\nfour:\n  intent: Fourth.\n  when: always\n  wip: true\n",
        SPEC.replace("Second thing.", "Second thing, changed.")
    );
    write(p, "oughts/top.yaml", &spec);
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let doc = status(p, &[]);
    let mut with_both = base.to_vec();
    with_both.extend(["needs", "rig_exists"]);
    let mut with_rig = base.to_vec();
    with_rig.push("rig_exists");
    for (name, drift, expected) in [
        ("one", "MODIFIED", &with_rig),
        ("two", "STALE", &with_both),
        ("three", "MISSING", &with_both),
        ("four", "WIP", &base.to_vec()),
    ] {
        let e = entry(&doc, name);
        assert_eq!(e["drift"], drift, "{e}");
        assert_eq!(keys(&e), *expected, "{e}");
    }
    write(p, ".oughta/rigs/one/rig.star", "def main(:\n");
    let e = entry(&status(p, &[]), "one");
    assert_eq!(
        (e["drift"].as_str(), keys(&e)),
        (
            Some("BROKEN"),
            with_rig.iter().map(|k| k.to_string()).collect::<Vec<_>>()
        )
    );
}

#[test]
fn status_json_abstract_fields() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/dir/inner.yaml",
        "intent: Inner.\nx:\n  intent: X.\n  when: always\n  wip: true\n",
    );
    let doc = status(p, &[]);
    for (name, intent) in [("top", "top"), ("dir", ""), ("inner", "Inner.")] {
        let e = entry(&doc, name);
        assert_eq!(
            keys(&e),
            ["name", "kind", "parent", "verdict", "intent"],
            "{e}"
        );
        assert_eq!(
            (e["kind"].as_str(), e["intent"].as_str()),
            (Some("abstract"), Some(intent))
        );
    }
    assert_eq!(entry(&doc, "top")["verdict"], "UNKNOWN", "not read yet");
    oughta(p).arg("run").assert().success();
    assert_eq!(entry(&status(p, &[]), "top")["verdict"], "PASS", "derived");
}

#[test]
fn status_json_verdict_counts_only_when_current() {
    let dir = locked_project();
    let p = dir.path();
    assert_eq!(entry(&status(p, &[]), "one")["verdict"], Value::Null);
    oughta(p).arg("run").assert().success();
    assert_eq!(entry(&status(p, &[]), "one")["verdict"], "PASS");
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First, changed."),
    );
    let e = entry(&status(p, &[]), "one");
    assert_eq!(
        (e["drift"].as_str(), &e["verdict"]),
        (Some("STALE"), &Value::Null)
    );
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(
        entry(&status(p, &[]), "one")["verdict"],
        "PASS",
        "same hashes again"
    );

    // Locked again after a change, so drift is OK but the reading is older: each of the
    // intent, the when and the rig alone.
    let spec = SPEC.replacen("when: always", "when: hourly", 1);
    let rig = "def cue(ctx: Context) -> bool:
    return True

def probe(ctx: Context) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";
    let set = |spec: &str, rig: &str| {
        write(p, "oughts/top.yaml", spec);
        write(p, ".oughta/rigs/one/rig.star", rig);
        let (code, out) = lock(p, &["one"]);
        assert_eq!(code, 0, "{out}");
        entry(&status(p, &[]), "one")
    };
    set(&spec, rig);
    oughta(p).arg("run").assert().success();
    assert_eq!(set(&spec, rig)["verdict"], "PASS");
    let edited_rig = format!(
        "{rig}# edited
"
    );
    for (what, spec, rig) in [
        (
            "intent",
            spec.replace("First thing.", "First, changed."),
            rig,
        ),
        (
            "when",
            spec.replace("when: hourly", "when: every two hours"),
            rig,
        ),
        ("rig", spec.clone(), edited_rig.as_str()),
    ] {
        let e = set(&spec, rig);
        assert_eq!(
            (e["drift"].as_str(), &e["verdict"]),
            (Some("OK"), &Value::Null),
            "{what} changed: {e}"
        );
    }
    assert_eq!(set(&spec, rig)["verdict"], "PASS", "same hashes again");
}

#[test]
fn status_json_ignores_verbose() {
    let dir = locked_project();
    let p = dir.path();
    let plain = status(p, &[]);
    assert_eq!(plain, status(p, &["-v"]));
    let e = entry(&plain, "one");
    assert_eq!(
        (e["intent"].as_str(), e["when"].as_str()),
        (Some("First thing."), Some("always"))
    );
}

#[test]
fn status_json_rig_exists_means_rig_folder() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    write(p, ".oughta/rigs/two/notes.txt", "no rig.star yet\n");
    let doc = status(p, &["--drift", "MISSING,BROKEN"]);
    assert_eq!(entry(&doc, "one")["rig_exists"], false);
    let two = entry(&doc, "two");
    assert_eq!(
        (two["drift"].as_str(), &two["rig_exists"]),
        (Some("BROKEN"), &json!(true))
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let one = entry(&status(p, &[]), "one");
    assert_eq!(
        (one["drift"].as_str(), &one["rig_exists"]),
        (Some("MISSING"), &json!(true))
    );
}

#[test]
fn status_json_agent_example() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/behavior.yaml",
        "intent: The app behaves as its users and the business expect.\n\nbilling:\n  intent: Customers are charged and refunded correctly.\n\n  refund_window:\n    intent: Orders can be refunded within 30 days of delivery, and not after.\n    when: whenever billing code changes\n",
    );
    let expected = r#"{
  "oughts": [
    { "name": "app", "kind": "abstract", "parent": null, "verdict": "UNKNOWN", "intent": "" },
    { "name": "behavior", "kind": "abstract", "parent": "app", "verdict": "UNKNOWN",
      "intent": "The app behaves as its users and the business expect." },
    { "name": "billing", "kind": "abstract", "parent": "behavior", "verdict": "UNKNOWN",
      "intent": "Customers are charged and refunded correctly." },
    { "name": "refund_window", "kind": "concrete", "parent": "billing", "drift": "MISSING", "verdict": null,
      "intent": "Orders can be refunded within 30 days of delivery, and not after.",
      "when": "whenever billing code changes", "needs": ["cue", "probe"], "rig_exists": false }
  ],
  "orphans": []
}"#;
    let expected: Value = serde_json::from_str(expected).unwrap();
    let got = status(p, &["--drift", "MISSING,STALE,MODIFIED,BROKEN"]);
    // Compared as text, so key order counts too.
    assert_eq!(
        serde_json::to_string_pretty(&got).unwrap(),
        serde_json::to_string_pretty(&expected).unwrap()
    );
}

#[test]
fn lock_summary_lists_requirement_changes() {
    let dir = locked_project();
    let p = dir.path();
    let spec = "intent: top\none:\n  intent: First thing, sharper.\n  when: always\ntwo:\n  intent: Second thing.\n  when: hourly\n  wip: true\nthree:\n  intent: Third thing.\n  when: always\n";
    write(p, "oughts/top.yaml", spec);
    write(p, ".oughta/rigs/three/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &["one", "two", "three"]);
    assert_eq!(code, 0, "{out}");
    let summary = "Requirement changes to relay to the human, in plain words:\n  Added:\n    three: Third thing. (when: always)\n  Changed:\n    one: First thing, sharper. (when: always)\n  Deactivated (marked WIP, no longer checked):\n    two: Second thing. (when: hourly)\n";
    assert!(out.contains(summary), "{out}");
    // A when-only change is a change too, shown with its current when.
    write(
        p,
        "oughts/top.yaml",
        &spec.replace("sharper.\n  when: always", "sharper.\n  when: hourly"),
    );
    let cue_rig = "def cue(ctx: Context) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    write(p, ".oughta/rigs/one/rig.star", cue_rig);
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Changed:\n    one: First thing, sharper. (when: hourly)\n"),
        "{out}"
    );
}

#[test]
fn lock_summary_removed_by_name() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\none:\n  intent: First thing.\n  when: always\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "Requirement changes to relay to the human, in plain words:\n  Removed:\n    two\n"
        ),
        "{out}"
    );
    assert!(
        !out.contains("Second thing"),
        "the old text isn't in the lock: {out}"
    );
}

#[test]
fn lock_summary_rig_only_changes() {
    let dir = locked_project();
    let p = dir.path();
    for name in ["one", "two"] {
        write(
            p,
            &format!(".oughta/rigs/{name}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with("\nNo requirement changes to relay to the human.\nRig changed, intent unchanged: one, two. Check that each rig still checks its whole intent.\n"),
        "{out}"
    );
}

#[test]
fn lock_summary_intent_only_changes() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First thing, sharper."),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Changed:\n    one: First thing, sharper. (when: always)\n"),
        "{out}"
    );
    assert!(
        out.ends_with("\nIntent or when changed, rig unchanged: one\n"),
        "{out}"
    );
    assert!(!out.contains("Rig changed"), "{out}");
    // A when-only change, with the rig unchanged, is listed the same way.
    let cue_rig = "def cue(ctx: Context) -> bool:
    return True

def probe(ctx: Context) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";
    let hourly = SPEC.replacen("when: always", "when: hourly", 1);
    write(p, "oughts/top.yaml", &hourly);
    write(p, ".oughta/rigs/one/rig.star", cue_rig);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    write(
        p,
        "oughts/top.yaml",
        &hourly.replace("when: hourly", "when: every two hours"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "  Changed:
    one: First thing. (when: every two hours)
"
        ),
        "{out}"
    );
    assert!(
        out.ends_with(
            "
Intent or when changed, rig unchanged: one
"
        ),
        "{out}"
    );
}

#[test]
fn lock_summary_nothing_changed() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("\nNo requirement changes.\n"), "{out}");
    assert!(!out.contains("relay"), "{out}");
}

#[test]
fn lock_never_reads_the_subject() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\nplain:\n  intent: Plain.\n  when: hourly\ndrilled:\n  intent: Drilled.\n  when: hourly\n",
    );
    // Cues and real probes that would fail if they ran.
    let plain = "def cue(ctx: Context) -> bool:\n    fail(\"cue ran\")\n\ndef probe(ctx: Context) -> Verdict:\n    fail(\"probe ran\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let drilled = "def cue(ctx: Context) -> bool:\n    fail(\"cue ran\")\n\ndef probe(ctx: Context) -> Verdict:\n    fail(\"probe ran\")\n\ndef judge(ctx: Context, param: int) -> Verdict:\n    if param > 10:\n        return Verdict.Fail(\"too big\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(judge, cases = [(3, Verdict.Pass), (42, Verdict.Fail)])\n";
    write(p, ".oughta/rigs/plain/rig.star", plain);
    write(p, ".oughta/rigs/drilled/rig.star", drilled);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("ran"), "{out}");
    for name in ["plain", "drilled"] {
        assert!(
            !p.join(".oughta/rigs").join(name).join("state").exists(),
            "{name}: lock recorded a reading"
        );
        assert!(read(p, ".oughta/oughta.lock").contains(&format!("  {name}:")));
    }
}

#[test]
fn help_contract_prints_the_whole_contract() {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let mut in_code = false;
    let mut headings = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        } else if !in_code && line.starts_with('#') {
            headings.push(line);
        }
    }
    assert_eq!(
        headings,
        [
            "# The rig contract",
            "## Rig layout and `main()`",
            "## Execution",
            "## Rig language: Starlark",
            "### Context",
            "### Environment variables",
            "### Store",
            "### Loading",
            "### Example cues",
            "## Results",
            "## Meta-oughts",
            "## Hashing boundary",
        ]
    );
    for part in [
        "# backups_fresh: \"once a day, in the morning\"",
        "# only_a_to_b: \"every time an import statement is added\"",
        "ctx.create_ctx_for_rig(\"NAME\")",
        "`oughta` hashes your rig folder",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(
        !text.contains("Implementation notes"),
        "implementer notes aren't printed"
    );
}
