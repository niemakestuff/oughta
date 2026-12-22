use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};
use serde_json::Value;

const SPEC: &str = "intent: t\nok:\n  intent: ok.\n  checked: always\nunread:\n  intent: unread.\n  checked: always\nmissing:\n  intent: missing.\n  checked: always\nb:\n  intent: b.\n  checked: always\ns:\n  intent: s.\n  checked: when asked\np:\n  intent: P.\n  w:\n    intent: w.\n    checked: always\n  v:\n    intent: v.\n    checked: always\n";

/// The detail column of the human line showing `name` with `symbol` and `label`.
fn shown(out: &str, symbol: &str, label: &str, name: &str) -> String {
    let (line, _) = line_of(out, symbol, label, name);
    line[format!("{symbol} {label:<8} {name}").len()..]
        .trim()
        .to_string()
}

fn detail(v: &Value, name: &str) -> Option<String> {
    let r = row(v, name);
    let keys = keys(r);
    match r.get("detail") {
        Some(d) => {
            assert_eq!(keys.last().map(String::as_str), Some("detail"), "{r}");
            Some(d.as_str().unwrap_or_else(|| panic!("{r}")).to_string())
        }
        None => None,
    }
}

#[test]
fn json_detail_as_in_human_output() {
    let dir = project(
        SPEC,
        &[
            ("ok", PASSING_RIG),
            ("unread", PASSING_RIG),
            ("missing", PASSING_RIG),
            ("b", PASSING_RIG),
            (
                "s",
                &cue_rig("    return Verdict.Fail(\"bad\x7f\x1b[31m\")"),
            ),
            ("w", PASSING_RIG),
            ("v", PASSING_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["ok", "unread", "b", "s", "w"]);
    assert_eq!(go(p, &["run", "ok"]).code, 0);
    assert_eq!(go(p, &["run", "s", "--skip-cue"]).code, 1);
    write(
        p,
        "oughts/t.yaml",
        &SPEC.replace("  intent: P.\n", "  intent: P.\n  wip: true\n"),
    );
    write(p, ".oughta/rigs/b/rig.star", "def main(:\n");

    // status: the human line's detail, but the reading time.
    let (_, v) = json(p, &["status"]);
    let human = go(p, &["status"]).stdout;
    assert_eq!(detail(&v, "ok"), None, "{v}");
    assert_eq!(detail(&v, "s"), None, "{v}");
    for (name, symbol, label, expected) in [
        ("unread", "·", "OK", Some("not read yet")),
        ("missing", "!", "MISSING", Some("not locked yet")),
        ("b", "!", "BROKEN", None),
        (
            "w",
            "-",
            "WIP",
            Some("(via p; still locked: run oughta lock)"),
        ),
        ("v", "-", "WIP", Some("(via p)")),
    ] {
        // Under the file's ought t, and w and v under p.
        let indent = if name == "w" || name == "v" { 2 } else { 1 };
        let indented = format!("{}{name}", "  ".repeat(indent));
        let got = detail(&v, name);
        assert_eq!(
            got,
            Some(shown(&human, symbol, label, &indented)),
            "{name}: {human}"
        );
        if let Some(expected) = expected {
            assert_eq!(got.as_deref(), Some(expected), "{name}");
        }
    }
    // A BROKEN reason with its location.
    let broken = detail(&v, "b").unwrap();
    assert!(broken.contains("rig.star:1:"), "{broken}");

    // run: a not_run row's drift detail, a skipped row's last reason, nothing for a read row.
    // A WIP ought with no lock entry shows only when named.
    let (_, v) = json(p, &["run", "ok", "missing", "b", "s", "w", "v"]);
    assert_eq!(detail(&v, "ok"), None, "{v}");
    assert_eq!(detail(&v, "missing").as_deref(), Some("not locked yet"));
    assert_eq!(detail(&v, "b"), Some(broken.clone()));
    assert_eq!(
        detail(&v, "w").as_deref(),
        Some("(via p; still locked: run oughta lock)")
    );
    assert_eq!(detail(&v, "v").as_deref(), Some("(via p)"));
    assert_eq!(row(&v, "s")["result"], "skipped");
    assert_eq!(detail(&v, "s").as_deref(), Some("bad\u{7f}\u{1b}[31m"));

    // drill: the same for its not_run rows.
    let (_, v) = json(p, &["drill", "v"]);
    assert_eq!(detail(&v, "v").as_deref(), Some("(via p)"), "{v}");

    // busy: the last reason, as for a skipped row.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/s/state/.guard"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run", "s"]);
    assert_eq!(row(&v, "s")["result"], "busy");
    assert_eq!(detail(&v, "s").as_deref(), Some("bad\u{7f}\u{1b}[31m"));
    held.unlock().unwrap();
}
