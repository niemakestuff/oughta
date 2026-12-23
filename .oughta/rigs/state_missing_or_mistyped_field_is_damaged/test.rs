use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, read, status_json, write};
use serde_json::{Map, Value, json};

/// A change to a state file's fields.
type Change = fn(&mut Map<String, Value>);

#[test]
fn state_missing_or_mistyped_field_is_damaged() {
    let rig = "def probe(ctx: ProbeContext[str]) -> Verdict:\n    had = ctx.read_store()\n    ctx.write_store(\"kept\")\n    if had == None:\n        return Verdict.Fail(\"no store\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = project_x(rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 1, "no store yet");
    assert_eq!(cmd(p, &["run"]).0, 0, "store kept");
    let last = ".oughta/rigs/x/state/last.json";
    let store = ".oughta/rigs/x/state/store.json";
    let (good_last, good_store) = (read(p, last), read(p, store));
    let restore = || {
        write(p, last, &good_last);
        write(p, store, &good_store);
    };
    // Compact JSON with its keys in another order is still read.
    let reordered = |rel: &str| {
        let v: Value = serde_json::from_str(&read(p, rel)).unwrap();
        let mut keys: Vec<(String, Value)> = v.as_object().unwrap().clone().into_iter().collect();
        keys.reverse();
        let text: Vec<String> = keys
            .iter()
            .map(|(k, v)| format!("{}:{v}", json!(k)))
            .collect();
        write(p, rel, &format!("{{{}}}", text.join(",")));
    };
    reordered(last);
    reordered(store);
    assert_eq!(status_json(p)["x"]["verdict"], "PASS");
    assert_eq!(cmd(p, &["run"]).0, 0, "the reordered store is read");
    restore();
    let edit = |rel: &str, change: Change| {
        let mut v: Value = serde_json::from_str(&read(p, rel)).unwrap();
        change(v.as_object_mut().unwrap());
        write(p, rel, &serde_json::to_string_pretty(&v).unwrap());
    };
    // A damaged last.json: no previous verdict.
    let last_cases: [(&str, Change); 5] = [
        ("last_passed_at missing", |m| {
            m.remove("last_passed_at");
        }),
        ("last_cue_ms missing", |m| {
            m.remove("last_cue_ms");
        }),
        ("history_length missing", |m| {
            m.remove("history_length");
        }),
        ("history_length a string", |m| {
            m.insert("history_length".into(), json!("2"));
        }),
        ("reason a number", |m| {
            m.insert("reason".into(), json!(0));
        }),
    ];
    for (case, change) in last_cases {
        edit(last, change);
        assert_eq!(status_json(p)["x"]["verdict"], Value::Null, "{case}");
        restore();
    }
    write(p, last, "not json\n");
    assert_eq!(status_json(p)["x"]["verdict"], Value::Null, "not json");
    restore();
    assert_eq!(status_json(p)["x"]["verdict"], "PASS");
    // A damaged store.json: the store reads as None.
    let store_cases: [(&str, Change); 3] = [
        ("stored_value missing", |m| {
            m.remove("stored_value");
        }),
        ("rig_hash missing", |m| {
            m.remove("rig_hash");
        }),
        ("intent_hash a number", |m| {
            m.insert("intent_hash".into(), json!(1));
        }),
    ];
    for (case, change) in store_cases {
        edit(store, change);
        assert_eq!(cmd(p, &["run"]).0, 1, "{case}: the store reads as None");
        restore();
    }
    write(p, store, "not json\n");
    assert_eq!(cmd(p, &["run"]).0, 1, "not json: the store reads as None");
}
