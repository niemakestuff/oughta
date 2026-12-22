use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, oughta, status_json, write};

const UNSURE_RIG: &str = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Unknown(\"unsure\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
const FAILING_RIG: &str = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";

fn spec(names: &[&str]) -> String {
    let mut s = String::from("intent: Top.\n");
    for n in names {
        s.push_str(&format!("{n}:\n  intent: {n} holds.\n  checked: always\n"));
    }
    s
}

/// Asserts `top`'s human line and its JSON entry.
fn assert_top(p: &std::path::Path, label: &str, detail: Option<&str>) {
    let line = status_line(p, &[], "top");
    assert!(line.starts_with(label), "{line}");
    let doc = status_json(p);
    match detail {
        Some(d) => {
            let rest = line.split_once(" top ").map(|(_, r)| r.trim_start());
            assert_eq!(rest, Some(d), "{line}");
            assert_eq!(doc["top"]["detail"], d, "{}", doc["top"]);
        }
        None => {
            assert!(line.ends_with(" top"), "{line}");
            assert!(doc["top"].get("detail").is_none(), "{}", doc["top"]);
        }
    }
}

#[test]
fn status_unknown_group_reason() {
    // Every cause, in order, counted.
    let dir = common::project();
    let p = dir.path();
    let names = ["stale", "modified", "broken", "parked", "unread", "unsure"];
    write(p, "oughts/top.yaml", &spec(&names));
    for n in names {
        let rig = if n == "unsure" {
            UNSURE_RIG
        } else {
            PASSING_RIG
        };
        write(p, &format!(".oughta/rigs/{n}/rig.star"), rig);
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_top(p, "? UNKNOWN", Some("6 oughts not read yet"));
    oughta(p).args(["run", "unsure"]).assert().code(1);
    let mut changed = spec(&[
        "missing", "stale", "modified", "broken", "parked", "unread", "unsure",
    ])
    .replace("stale holds.", "stale holds, changed.");
    changed = changed.replace(
        "parked holds.\n  checked: always\n",
        "parked holds.\n  checked: always\n  wip: true\n",
    );
    write(p, "oughts/top.yaml", &changed);
    write(p, ".oughta/rigs/missing/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/modified/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    std::fs::remove_dir_all(p.join(".oughta/rigs/broken")).unwrap();
    assert_top(
        p,
        "? UNKNOWN",
        Some(
            "1 ought not locked yet, 2 changed since lock, 1 broken, 1 WIP still locked, 1 not read yet, 1 UNKNOWN",
        ),
    );

    // FAIL and PASS groups have no detail, even with unread oughts under them.
    let dir = locked_project();
    let p = dir.path();
    assert_top(p, "? UNKNOWN", Some("2 oughts not read yet"));
    oughta(p).args(["run", "one"]).assert().success();
    assert_top(p, "? UNKNOWN", Some("1 ought not read yet"));
    write(p, ".oughta/rigs/one/rig.star", FAILING_RIG);
    lock(p, &[]);
    oughta(p).args(["run", "one"]).assert().code(1);
    assert_top(p, "✗ FAIL", None);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    lock(p, &[]);
    oughta(p).arg("run").assert().success();
    assert_top(p, "✓ PASS", None);
}
