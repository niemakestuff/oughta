use crate::common;
use crate::helpers::workflow::*;
use common::{lock, oughta, write};
use serde_json::Value;

#[test]
fn status_json_verdict_counts_only_when_current() {
    let dir = locked_project();
    let p = dir.path();
    assert_eq!(entry(&status(p, &[]), "one")["verdict"], Value::Null);
    oughta(p).arg("run").assert().success();
    assert_eq!(entry(&status(p, &[]), "one")["verdict"], "PASS");
    write(
        p,
        "oughts/top.yaml",
        &SPEC.replace("First thing.", "First, changed."),
    );
    let e = entry(&status(p, &[]), "one");
    assert_eq!(
        (e["drift"].as_str(), &e["verdict"]),
        (Some("STALE"), &Value::Null)
    );
    write(p, "oughts/top.yaml", SPEC);
    assert_eq!(
        entry(&status(p, &[]), "one")["verdict"],
        "PASS",
        "same hashes again"
    );

    // Locked again after a change, so drift is OK but the reading is older: each of the
    // intent, the checked and the rig alone.
    let spec = SPEC.replacen("checked: always", "checked: hourly", 1);
    let rig = "def cue(ctx: CueContext) -> bool:
    return True

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";
    let set = |spec: &str, rig: &str| {
        write(p, "oughts/top.yaml", spec);
        write(p, ".oughta/rigs/one/rig.star", rig);
        let (code, out) = lock(p, &["one"]);
        assert_eq!(code, 0, "{out}");
        entry(&status(p, &[]), "one")
    };
    set(&spec, rig);
    oughta(p).arg("run").assert().success();
    assert_eq!(set(&spec, rig)["verdict"], "PASS");
    let edited_rig = format!(
        "{rig}# edited
"
    );
    for (what, spec, rig) in [
        (
            "intent",
            spec.replace("First thing.", "First, changed."),
            rig,
        ),
        (
            "checked",
            spec.replace("checked: hourly", "checked: every two hours"),
            rig,
        ),
        ("rig", spec.clone(), edited_rig.as_str()),
    ] {
        let e = set(&spec, rig);
        assert_eq!(
            (e["drift"].as_str(), &e["verdict"]),
            (Some("OK"), &Value::Null),
            "{what} changed: {e}"
        );
    }
    assert_eq!(set(&spec, rig)["verdict"], "PASS", "same hashes again");
}
