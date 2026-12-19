use crate::common;
use crate::helpers::run::*;
use common::oughta;
use serde_json::Value;

#[test]
fn g04_store_advances_only_when_it_should() {
    let rig = format!(
        "{COUNTER_CUE}\ndef probe(ctx: ProbeContext[int], OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(\"offline\")\n    return Verdict.Fail(\"store was %d\" % (ctx.read_store() or 0))\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
    );
    let dir = setup("on every other run", &rig);
    let p = dir.path();
    let go = |v: &str| {
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        let j: Value = serde_json::from_slice(&out.stdout).unwrap();
        j["oughts"][0].clone()
    };
    // UNKNOWN: the cue's write is discarded, so the next cue sees None again and fires.
    assert_eq!(go("unknown")["verdict"], "UNKNOWN");
    assert!(!p.join(".oughta/rigs/x/state/store.json").exists());
    let row = go("fail");
    assert_eq!(
        (row["result"].as_str(), row["reason"].as_str()),
        (Some("read"), Some("store was 1"))
    );
    // FAIL kept the store (1); this cue sees 1 and skips, and SKIPPED keeps its write (2).
    assert_eq!(go("fail")["result"], "skipped");
    assert_eq!(go("fail")["reason"], "store was 3");
}

#[test]
fn g04_store_kept_on_pass_dropped_on_error_and_in_drills() {
    // Every reading adds one to the store; the drill probe writes its case number.
    let rig = "def probe(ctx: ProbeContext[int], OUGHTA_V: str) -> Verdict:\n    n = ctx.read_store() or 0\n    ctx.write_store(n + 1)\n    if OUGHTA_V == \"error\":\n        fail(\"boom\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"store was %d\" % n)\n\ndef case(ctx: ProbeContext[int], param: int) -> Verdict:\n    ctx.write_store(100 + param)\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = setup("always", rig);
    let p = dir.path();
    let store = || std::fs::read_to_string(p.join(".oughta/rigs/x/state/store.json")).ok();
    // Locking ran the drill cases: they left no store.
    assert_eq!(store(), None);
    let go = |v: &str| {
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        let j: Value = serde_json::from_slice(&out.stdout).unwrap();
        j["oughts"][0].clone()
    };
    // PASS keeps the write.
    assert_eq!(go("pass")["verdict"], "PASS");
    let kept = store().expect("PASS keeps the store");
    // ERROR drops it, even after write_store.
    assert_eq!(go("error")["verdict"], "ERROR");
    assert_eq!(store().as_deref(), Some(kept.as_str()));
    // Drill probes never keep theirs.
    let out = oughta(p).arg("drill").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(store().as_deref(), Some(kept.as_str()));
    assert_eq!(go("fail")["reason"], "store was 1");
}
