use crate::common;
use crate::helpers::rig::*;
use common::{lock, read, setup, write};

#[test]
fn store_starts_fresh_when_it_no_longer_fits() {
    let body = "    n = ctx.read_store()\n    ctx.write_store((n or 0) + 1)\n    return Verdict.Fail(\"n=%s\" % n)";
    let dir = setup("always", &probe_rig("[int]", body));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    let store = read(p, ".oughta/rigs/x/state/store.json");
    assert!(store.contains("rig_hash"), "{store}");
    // A value that no longer matches the type reads as None.
    std::fs::write(
        p.join(".oughta/rigs/x/state/store.json"),
        store.replace("\"value\": 2", "\"value\": \"two\""),
    )
    .unwrap();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // An unreadable store reads as None.
    write(p, ".oughta/rigs/x/state/store.json", "{ broken");
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // A changed rig starts fresh.
    let rig = read(p, ".oughta/rigs/x/rig.star");
    write(p, ".oughta/rigs/x/rig.star", &format!("{rig}# changed\n"));
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // So does a changed intent.
    let spec = read(p, "oughts/t.yaml");
    write(p, "oughts/t.yaml", &spec.replace("X.", "X, reworded."));
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
    // And a changed when, with the rig unchanged.
    let cue = "def cue(ctx: CueContext[int]) -> bool:\n    return True\n\n";
    let rig = probe_rig("[int]", body).replace(
        "return Rig().set_probe",
        "return Rig().set_cue(cue).set_probe",
    );
    let dir = setup("hourly", &format!("{cue}{rig}"));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    let spec = read(p, "oughts/t.yaml");
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("when: hourly", "when: every two hours"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
}
