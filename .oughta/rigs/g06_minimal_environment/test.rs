use crate::common;
use crate::helpers::run::*;
use common::oughta;
use serde_json::Value;

#[test]
fn g06_minimal_environment() {
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let body = format!(
        "    out = ctx.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s\" % (\"OUGHTA_FOO=bar\" in out, \"OUGHTA_SECRET\" in out, \"OUGHTA_IS_RUNNING=\" in out))"
    );
    let dir = setup("always", &probe_rig(", OUGHTA_FOO: str", &body, 10000));
    let out = oughta(dir.path())
        .args(["run", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .env("OUGHTA_SECRET", "s")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["reason"], "True False True");
    // A required variable that isn't set is ERROR naming it; a default is used otherwise.
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "ERROR");
    assert!(r.contains("OUGHTA_FOO"), "{r}");
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_FOO: str = \"dflt\"",
            "    return Verdict.Fail(OUGHTA_FOO)",
            3000,
        ),
    );
    assert_eq!(verdict_of(dir.path()).2, "dflt");
}
