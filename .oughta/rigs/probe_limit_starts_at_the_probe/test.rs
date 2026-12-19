use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn probe_limit_starts_at_the_probe() {
    // Loading the rig, main() and the cue take far longer than the probe's 100 ms: the cue waits
    // 300 ms for a command it stops; the probe itself returns at once.
    let sleep = common::sleep_cmd(5);
    let rig = format!(
        "def busy(n: int) -> int:\n    t = 0\n    for i in range(n):\n        t += i\n    return t\n\n\
def cue(ctx: CueContext) -> bool:\n    ctx.run_command({sleep}, timeout_in_ms = 300)\n    return busy(10000) >= 0\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    busy(60000)\n    return Rig().set_cue(cue).set_probe(probe, timeout_in_ms = 100)\n"
    );
    let dir = setup("when asked", &rig);
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(row["verdict"], "PASS", "{row}");
    assert!(
        row["cue_ms"].as_u64().is_some_and(|ms| ms >= 300),
        "the cue took longer than the probe's limit: {row}"
    );
}
