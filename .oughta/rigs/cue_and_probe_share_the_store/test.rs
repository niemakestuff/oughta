use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::read;
use serde_json::Value;

#[test]
fn cue_and_probe_share_the_store() {
    let rig = "def cue(ctx: CueContext[list[str]]) -> bool:\n    ctx.write_store((ctx.read_store() or []) + [\"cue\"])\n    return True\n\n\
def probe(ctx: ProbeContext[list[str]], OUGHTA_V: str) -> Verdict:\n    seen = \",\".join(ctx.read_store() or [])\n    ctx.write_store((ctx.read_store() or []) + [\"probe\"])\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(seen)\n    return Verdict.Fail(seen)\n\n\
def main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let dir = locked(&[("x", "every run", rig)]);
    let p = dir.path();
    let store = || read(p, ".oughta/rigs/x/state/store.json");
    // The probe reads what the cue wrote in the same reading.
    assert_eq!(verdict(p, "x", &["run"], &[("OUGHTA_V", "fail")]).1, "cue");
    // The copy is saved as a whole after the probe.
    let saved: Value = serde_json::from_str(&store()).unwrap();
    assert_eq!(saved["stored_value"], serde_json::json!(["cue", "probe"]));
    // On UNKNOWN, neither the cue's nor the probe's write is kept.
    assert_eq!(
        verdict(p, "x", &["run"], &[("OUGHTA_V", "unknown")]).1,
        "cue,probe,cue"
    );
    let kept: Value = serde_json::from_str(&store()).unwrap();
    assert_eq!(kept["stored_value"], serde_json::json!(["cue", "probe"]));
}
