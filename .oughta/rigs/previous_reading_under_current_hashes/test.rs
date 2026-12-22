use crate::common;
use crate::helpers::rig::*;
use common::{lock, read, setup, write};

#[test]
fn previous_reading_is_from_the_current_hashes() {
    let body = "    last = ctx.previous_reading\n    if last == None:\n        print(\"previous: none\")\n    else:\n        print(\"previous: %s passed_at=%s read_at=%s\" % (last.verdict_kind, last.last_passed_at != None, last.read_at.date_iso != \"\"))\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"bad\")";
    let dir = setup("always", &probe_rig(", OUGHTA_V: str", body));
    let p = dir.path();
    let go = |v: &str| {
        run_x(p, &[], &[("OUGHTA_V", v)]);
        read(p, ".oughta/rigs/x/state/last.output")
            .trim()
            .to_string()
    };
    assert_eq!(go("fail"), "previous: none");
    assert_eq!(
        go("pass"),
        "previous: Verdict.Fail passed_at=False read_at=True"
    );
    assert_eq!(
        go("fail"),
        "previous: Verdict.Pass passed_at=True read_at=True"
    );
    // A new intent: the last reading no longer counts.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X, reworded.\n  checked: always\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(go("fail"), "previous: none");
}
