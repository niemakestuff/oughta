use crate::common;
use crate::helpers::rig_checks::*;
use common::{oughta, read, setup};
use serde_json::Value;

#[test]
fn command_output_stays_in_rig() {
    // One command writes a marker to standard output, another one to standard error.
    let (echo, echo_error) = if cfg!(windows) {
        (
            "[\"cmd\", \"/c\", \"echo OUGHTA_MARKER_7\"]",
            "[\"cmd\", \"/c\", \"echo OUGHTA_MARKER_8 1>&2\"]",
        )
    } else {
        (
            "[\"echo\", \"OUGHTA_MARKER_7\"]",
            "[\"sh\", \"-c\", \"echo OUGHTA_MARKER_8 >&2\"]",
        )
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    r = ctx.run_command({echo})\n    r2 = ctx.run_command({echo_error})\n    return Verdict.Fail(\"seen %s %s\" % (\"OUGHTA_MARKER_7\" in r.value.standard_output, \"OUGHTA_MARKER_8\" in r2.value.standard_error))"
            ),
        ),
    );
    let p = dir.path();
    let out = oughta(p)
        .args(["run", "x", "--format", "json"])
        .output()
        .unwrap();
    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    let v: Value = serde_json::from_str(&stdout).unwrap_or_else(|_| panic!("{stdout}{stderr}"));
    let r = &v["oughts"][0];
    assert_eq!(
        (&r["reason"], &r["output"]),
        (&"seen True True".into(), &"".into())
    );
    for marker in ["OUGHTA_MARKER_7", "OUGHTA_MARKER_8"] {
        for file in ["last.json", "last.output", "history.jsonl"] {
            let text = read(p, &format!(".oughta/rigs/x/state/{file}"));
            assert!(!text.contains(marker), "{file}: {text}");
        }
        assert!(!stdout.contains(marker), "oughta's output: {stdout}");
        assert!(!stderr.contains(marker), "oughta's errors: {stderr}");
    }
}
