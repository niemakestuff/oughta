use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, human};

#[test]
fn run_json_leaves_the_exit_code_to_the_process() {
    let dir = project(
        &spec(&[("y", "always"), ("x", "always")], ""),
        &[("y", &fail_rig("bad")), ("x", PASSING_RIG)],
    );
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill"] {
        for (targets, expected) in [(&[][..], 1), (&["x"][..], 0), (&["y"][..], 1)] {
            let args: Vec<&str> = [command].iter().chain(targets).copied().collect();
            let (code, v) = json(p, &args);
            // No exit code in the document, at the top or in a row: the process's is the only one.
            assert!(v.get("exit_code").is_none(), "{v}");
            for row in v["oughts"].as_array().unwrap() {
                assert!(row.get("exit_code").is_none(), "{row}");
            }
            // The same as with human output.
            assert_eq!(human(p, &args).0, code, "{args:?}");
            assert_eq!(code, expected, "{args:?}: {v}");
        }
    }
}
