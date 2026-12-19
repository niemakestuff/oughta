use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, read, status_json, write};
use serde_json::{Value, json};

#[test]
fn state_unknown_field_is_damaged() {
    let rig = "def probe(ctx: ProbeContext[str]) -> Verdict:\n    had = ctx.read_store()\n    ctx.write_store(\"kept\")\n    if had == None:\n        return Verdict.Fail(\"no store\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = project_x(rig);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(cmd(p, &["run"]).0, 1, "no store yet");
    assert_eq!(cmd(p, &["run"]).0, 0, "store kept");
    assert_eq!(status_json(p)["x"]["verdict"], "PASS");
    let add_field = |f: &str| {
        let rel = format!(".oughta/rigs/x/state/{f}");
        let mut v: Value = serde_json::from_str(&read(p, &rel)).unwrap();
        v["extra"] = json!(1);
        write(p, &rel, &serde_json::to_string_pretty(&v).unwrap());
    };
    add_field("last.json");
    assert_eq!(status_json(p)["x"]["verdict"], Value::Null);
    add_field("store.json");
    assert_eq!(cmd(p, &["run"]).0, 1, "the damaged store reads as None");
}
