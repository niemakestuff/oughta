use crate::common;
use crate::naming::spelling_problem;
use common::{output, read, write};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// Words too generic to be a name on their own: say what it is (`format_version`, not `version`).
const GENERIC: &[&str] = &[
    "version", "data", "info", "value", "type", "misc", "other", "time", "timeout",
];

/// A rig whose cue stores a number, so every state file is written.
const RIG: &str = "def cue(ctx: CueContext[int]) -> bool:\n    ctx.write_store(1)\n    return True\n\ndef probe(ctx: ProbeContext[int]) -> Verdict:\n    print(\"looked\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

/// A rig whose cue says not now, so run gives it a skipped row, and whose drill probe gets what
/// its cases expect; when it always passes, it doesn't, and drill lists the mismatch.
const SKIPPED_RIG: &str = "def cue(ctx: CueContext) -> bool:\n    return False\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"nope\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail(\"nope\"))])\n";

/// The names collected: those that stand alone, with nothing around them saying what they are,
/// and every name, nested ones too.
#[derive(Default)]
struct Names {
    alone: BTreeSet<String>,
    all: BTreeSet<String>,
}

impl Names {
    /// The fields of one file or output: its top-level keys stand alone; the keys under them are
    /// named in their context. A map under one of `named` is keyed by names from the project
    /// (ought names), not fields.
    fn fields(&mut self, value: &Value, named: &[&str]) {
        if let Value::Object(map) = value {
            self.alone.extend(map.keys().cloned());
        }
        self.nested(value, named);
    }

    fn nested(&mut self, value: &Value, named: &[&str]) {
        match value {
            Value::Object(map) => {
                for (key, inner) in map {
                    self.all.insert(key.clone());
                    match inner {
                        Value::Object(entries) if named.contains(&key.as_str()) => {
                            for entry in entries.values() {
                                self.nested(entry, named);
                            }
                        }
                        _ => self.nested(inner, named),
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|i| self.nested(i, named)),
            _ => {}
        }
    }

    fn alone(&mut self, name: String) {
        self.all.insert(name.clone());
        self.alone.insert(name);
    }
}

/// What's wrong with a name that stands alone, if it's a generic word.
fn generic_problem(name: &str) -> Option<String> {
    GENERIC.contains(&name).then(|| {
        format!("`{name}` is a generic word on its own: say what it is, as in format_version")
    })
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

fn yaml(text: &str) -> Value {
    serde_saphyr::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

fn stdout(p: &Path, args: &[&str]) -> String {
    output(p, args).1
}

#[test]
fn names_say_what_they_are() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X holds.\n  checked: when asked\n  wip: false\ny:\n  intent: Y holds.\n  checked: when asked\n",
    );
    write(p, ".oughta/rigs/x/rig.star", RIG);
    write(p, ".oughta/rigs/y/rig.star", SKIPPED_RIG);
    let locked = output(p, &["lock"]);
    assert_eq!(locked.0, 0, "{locked:?}");
    let mut names = Names::default();
    // The spec: an ought's fields, not its children.
    let spec = yaml(&read(p, "oughts/t.yaml"));
    for (key, value) in spec["x"].as_object().unwrap() {
        assert!(!value.is_object(), "{key}");
        names.alone(key.clone());
    }
    // The lock and the state files.
    names.fields(&yaml(&read(p, ".oughta/oughta.lock")), &["oughts"]);
    let run = stdout(p, &["run", "--format", "json"]);
    let state = ".oughta/rigs/x/state";
    names.fields(&json(&read(p, &format!("{state}/last.json"))), &[]);
    names.fields(&json(&read(p, &format!("{state}/store.json"))), &[]);
    for line in read(p, &format!("{state}/history.jsonl")).lines() {
        names.fields(&json(line), &[]);
    }
    // Every --format json output, an error's too.
    for text in [
        run,
        stdout(p, &["drill", "--format", "json"]),
        stdout(p, &["status", "--format", "json"]),
        stdout(p, &["history", "--format", "json"]),
        stdout(p, &["history", "--stats", "--format", "json"]),
        stdout(p, &["status", "no_such_ought", "--format", "json"]),
    ] {
        names.fields(&json(&text), &[]);
    }
    // A drilled row with a mismatch.
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &SKIPPED_RIG.replace("param == 1", "param > 0"),
    );
    let drilled = stdout(
        p,
        &["drill", "y", "--drift", "MODIFIED", "--format", "json"],
    );
    assert!(drilled.contains("\"mismatches\""), "{drilled}");
    names.fields(&json(&drilled), &[]);
    // Audit logs, as the format's template in `oughta help audit` shows them.
    let audit = stdout(p, &["help", "audit"]);
    let start = audit
        .find("```yaml\nformat_version")
        .expect("the log template")
        + 8;
    let template = &audit[start..start + audit[start..].find("```").unwrap()];
    names.fields(&yaml(template), &["oughts"]);
    // Every command's flags, but --help and --version, which every command line program has.
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let help = stdout(p, &[command, "--help"]);
        for flag in help.split_whitespace().filter_map(|w| w.strip_prefix("--")) {
            let flag: String = flag
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                .collect();
            if !flag.is_empty() && flag != "help" && flag != "version" {
                names.alone(flag);
            }
        }
    }
    for (known, alone) in [
        ("checked", true),
        ("format_version", true),
        ("history_length", true),
        ("checked_hash", true),
        ("stored_value", true),
        ("last_cue_ms", true),
        ("findings", true),
        ("orphans", true),
        ("skip-cue", true),
        ("agents-md", true),
        ("maximum_probe_ms", false),
        ("oughta_version", false),
        ("code", false),
        ("mismatches", false),
        ("expected_reason_contains", false),
        ("got", false),
    ] {
        assert!(
            names.all.contains(known) && names.alone.contains(known) == alone,
            "{known} wasn't collected as it should be: {:?}, {:?}",
            names.alone,
            names.all
        );
    }
    let mut wrong: Vec<String> = names
        .alone
        .iter()
        .filter_map(|n| generic_problem(n))
        .collect();
    wrong.extend(names.all.iter().filter_map(|n| spelling_problem(n)));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The rules refuse what they should.
    for name in ["version", "data", "value", "type", "timeout"] {
        assert!(generic_problem(name).is_some(), "{name} passed");
    }
    for name in ["max_probe_ms", "timeout", "delay_ms", "skip-cmd"] {
        assert!(spelling_problem(name).is_some(), "{name} passed");
    }
}
