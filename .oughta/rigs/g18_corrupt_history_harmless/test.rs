use crate::common;
use crate::helpers::run::*;
use common::{oughta, write};
use serde_json::Value;

#[test]
fn g18_corrupt_history_harmless() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    let p = dir.path();
    run(p, &[]);
    let hist = p.join(".oughta/rigs/x/state/history.jsonl");
    let mut text = std::fs::read_to_string(&hist).unwrap();
    text.push_str("{\"verdict\": \"PA");
    std::fs::write(&hist, text).unwrap();
    let out = oughta(p).arg("history").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("skipped unreadable line 2"));
    // A line cut inside a character spoils only that line.
    let mut bytes = std::fs::read(&hist).unwrap();
    bytes.extend_from_slice(b"\n{\"verdict\":\"FAIL\",\"reason\":\"caf\xc3");
    std::fs::write(&hist, bytes).unwrap();
    let out = oughta(p).arg("history").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("skipped unreadable line 3"));
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("✓ PASS"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    // A damaged last.json means no previous verdict.
    write(p, ".oughta/rigs/x/state/last.json", "{ broken");
    let s = common::status_json(p);
    assert_eq!(s["x"]["verdict"], Value::Null);
    assert_eq!(run(p, &[]).0, 0);
}
