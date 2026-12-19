use crate::common;
use crate::helpers::rig_checks::*;
use common::{oughta, setup};

#[test]
fn slow_cue_reason_says_the_fix() {
    let rig = format!(
        "def due(ctx: CueContext) -> bool:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "ERROR".into(),
            "E0420: the cue for x took over 1s. Cues must be very fast; move slow work into the probe"
                .into()
        )
    );
    let out = oughta(dir.path()).args(["run", "x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "an ERROR reading exits 1");
}
