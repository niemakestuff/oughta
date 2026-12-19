use crate::common;
use crate::helpers::rig_checks::*;
use common::{read, setup};

#[test]
fn command_output_stays_in_rig() {
    let echo = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo OUGHTA_MARKER_7\"]"
    } else {
        "[\"echo\", \"OUGHTA_MARKER_7\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    r = ctx.run_command({echo})\n    return Verdict.Fail(\"seen %s\" % (\"OUGHTA_MARKER_7\" in r.value.standard_output))"
            ),
        ),
    );
    let p = dir.path();
    let r = row(p, &[], &[]);
    assert_eq!(
        (&r["reason"], &r["output"]),
        (&"seen True".into(), &"".into())
    );
    for file in ["last.json", "last.output", "history.jsonl"] {
        let text = read(p, &format!(".oughta/rigs/x/state/{file}"));
        assert!(!text.contains("OUGHTA_MARKER_7"), "{file}: {text}");
    }
}
