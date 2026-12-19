use crate::common;
use crate::helpers::run::*;
use common::{lock, oughta, write};
use serde_json::Value;

#[test]
fn g01_failure_stays_visible() {
    // The cue fires on every other run: the store counts runs (None, 1, 2 …; fires when even).
    let rig = format!(
        "{COUNTER_CUE}\ndef probe(ctx: ProbeContext[int], OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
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
        (out.status.code().unwrap(), j["oughts"][0].clone())
    };
    let (code, row) = go("fail");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (1, Some("read"), Some("FAIL"))
    );
    // Skipped: the FAIL stays and counts.
    let (code, row) = go("pass");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (1, Some("skipped"), Some("FAIL"))
    );
    let (code, _) = go("pass");
    assert_eq!(code, 0);
    let (code, row) = go("fail");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (0, Some("skipped"), Some("PASS"))
    );
    // A changed rig starts fresh: its store and last verdict no longer count.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{rig}# changed
"
        ),
    );
    lock(p, &["x"]);
    let (code, row) = go("pass");
    assert_eq!((code, row["result"].as_str()), (0, Some("read")));
    // A skip with no verdict under the current rig counts as not passing.
    std::fs::remove_file(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let human = oughta(p)
        .arg("run")
        .env("OUGHTA_V", "pass")
        .output()
        .unwrap();
    assert_eq!(human.status.code(), Some(1));
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.contains("cue skipped") && text.contains("oughta run x --skip-cue"),
        "{text}"
    );
}

#[test]
fn g01_error_and_unknown_stay_visible() {
    // The cue fires only when OUGHTA_FIRE is yes, so each run reads or skips on demand.
    let rig = "def cue(ctx: CueContext, OUGHTA_FIRE: str) -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: ProbeContext, OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"error\":\n        fail(\"boom\")\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(\"offline\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n";
    for (v, verdict) in [("error", "ERROR"), ("unknown", "UNKNOWN")] {
        let dir = setup("when asked", rig);
        let p = dir.path();
        let go = |fire: &str, v: &str| {
            let out = oughta(p)
                .args(["run", "--format", "json"])
                .env("OUGHTA_FIRE", fire)
                .env("OUGHTA_V", v)
                .output()
                .unwrap();
            let j: Value = serde_json::from_slice(&out.stdout).unwrap();
            let row = &j["oughts"][0];
            (
                out.status.code().unwrap(),
                row["result"].as_str().unwrap_or("").to_string(),
                row["verdict"].as_str().unwrap_or("").to_string(),
            )
        };
        assert_eq!(go("yes", v), (1, "read".into(), verdict.into()));
        // Skipped, with a probe that would now pass: the last verdict stays and counts.
        assert_eq!(go("no", "pass"), (1, "skipped".into(), verdict.into()));
        assert_eq!(go("no", "pass"), (1, "skipped".into(), verdict.into()));
        // Only a new reading clears it.
        assert_eq!(go("yes", "pass"), (0, "read".into(), "PASS".into()));
        assert_eq!(go("no", v), (0, "skipped".into(), "PASS".into()));
    }
}
