use crate::common;
use crate::helpers::rig_checks::*;
use common::{read, setup};

#[test]
fn store_shared_within_reading() {
    let rig = "def due(ctx: CueContext[str]) -> bool:\n    ctx.write_store(\"from the cue\")\n    return True\n\ndef probe(ctx: ProbeContext[str]) -> Verdict:\n    seen = ctx.read_store()\n    ctx.write_store(\"from the probe\")\n    return Verdict.Fail(\"%s, then %s\" % (seen, ctx.read_store()))\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n";
    let dir = setup("hourly", rig);
    let p = dir.path();
    assert_eq!(
        verdict(p, &[]),
        ("FAIL".into(), "from the cue, then from the probe".into())
    );
    assert!(read(p, ".oughta/rigs/x/state/store.json").contains("\"from the probe\""));
}
