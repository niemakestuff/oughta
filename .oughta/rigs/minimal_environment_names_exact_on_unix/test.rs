use crate::common;
use crate::helpers::rig_runtime::*;
use common::{oughta, setup};
use serde_json::Value;

#[test]
fn minimal_environment_names_exact_on_unix() {
    let list = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    out = ctx.run_command({list}).value.standard_output\n    return Verdict.Fail(\"passed %s\" % (\"lc_oughta_lower=1\" in out))"
            ),
        ),
    );
    let (v, reason) = verdict(dir.path(), &[("lc_oughta_lower", "1")]);
    assert_eq!(v, "FAIL", "{reason}");
    // Windows names are case-insensitive, so `lc_…` is an `LC_*` variable there.
    let expected = if cfg!(windows) { "True" } else { "False" };
    assert_eq!(reason, format!("passed {expected}"));

    // The same for PATH: on Unix `path` isn't passed; on Windows `Path` is PATH, so commands are
    // found through it.
    let path = std::env::var("PATH").unwrap();
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    out = ctx.run_command({list})\n    return Verdict.Fail(\"ran %s, passed %s\" % (out.is_ok, out.is_ok and \"path=/oughta-lower\" in out.value.standard_output))"
            ),
        ),
    );
    let mut cmd = oughta(dir.path());
    cmd.args(["run", "x", "--format", "json"]);
    if cfg!(windows) {
        cmd.env_remove("PATH").env("Path", &path);
    } else {
        cmd.env("path", "/oughta-lower");
    }
    let out = cmd.output().unwrap();
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        doc["oughts"][0]["reason"], "ran True, passed False",
        "{doc}"
    );
}
