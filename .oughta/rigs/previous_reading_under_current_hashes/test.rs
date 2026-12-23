use crate::common;
use crate::helpers::rig::*;
use common::{lock, read, setup, write};

#[test]
fn previous_reading_is_from_the_current_hashes() {
    let body = "    last = ctx.previous_reading\n    if last == None:\n        print(\"previous: none\")\n    else:\n        print(\"previous: %s passed_at=%s read_at=%s\" % (last.verdict_kind, last.last_passed_at != None, last.read_at.date_iso != \"\"))\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"bad\")";
    let dir = setup("always", &probe_rig(", OUGHTA_V: str", body));
    let p = dir.path();
    let go_in = |p: &std::path::Path, v: &str| {
        run_x(p, &[], &[("OUGHTA_V", v)]);
        read(p, ".oughta/rigs/x/state/last.output")
            .trim()
            .to_string()
    };
    let go = |v: &str| go_in(p, v);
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
    // A changed rig, with the intent and checked unchanged.
    assert_eq!(
        go("pass"),
        "previous: Verdict.Fail passed_at=False read_at=True"
    );
    let rig = read(p, ".oughta/rigs/x/rig.star");
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{rig}# changed
"
        ),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(go("fail"), "previous: none");
    // A changed checked, with the intent and rig unchanged: it needs a cue to be anything but
    // always.
    let cue = "def cue(ctx: CueContext) -> bool:
    return True

";
    let rig = probe_rig(", OUGHTA_V: str", body)
        .replace("return Rig().probe", "return Rig().cue(cue).probe");
    let dir = setup("hourly", &format!("{cue}{rig}"));
    let p = dir.path();
    assert_eq!(go_in(p, "pass"), "previous: none");
    assert_eq!(
        go_in(p, "fail"),
        "previous: Verdict.Pass passed_at=True read_at=True"
    );
    let spec = read(p, "oughts/t.yaml");
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("checked: hourly", "checked: every two hours"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(go_in(p, "fail"), "previous: none");
}
