use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_run_command_arguments_checked() {
    let member = "run_command";
    let mut cases = vec![
        (
            "any_of(\"git --version\")".to_string(),
            format!("ctx.{member} takes a list of strings"),
        ),
        (
            "any_of([\"git\", 1])".to_string(),
            format!("ctx.{member}: every argument must be a string"),
        ),
    ];
    for timeout in [
        "0",
        "-5",
        "2147483648",
        "any_of(\"5\")",
        "any_of(1.5)",
        "any_of(True)",
    ] {
        cases.push((
            format!("[\"git\", \"--version\"], timeout_in_ms = {timeout}"),
            format!("ctx.{member}: timeout_in_ms must be a positive integer, at most 2147483647"),
        ));
    }
    for name in ["working_directory", "standard_input"] {
        for value in ["any_of(1)", "any_of([\"sub\"])", "any_of(True)"] {
            cases.push((
                format!("[\"git\", \"--version\"], {name} = {value}"),
                format!("ctx.{member}: {name} must be a string"),
            ));
        }
    }
    for (arguments, why) in cases {
        assert_error(
            &probe_rig(
                "",
                &format!("    ctx.{member}({arguments})\n    return Verdict.Pass"),
            ),
            &why,
        );
    }
    // Seen by the typechecker: BROKEN.
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    ctx.run_command(\"git --version\")\n    return Verdict.Pass",
        ),
        "BROKEN",
    );
    for misuse in [
        "working_directory = 1",
        "standard_input = [\"a\"]",
        "workdir = \"sub\"",
        "timeout_in_ms = \"5\"",
        "timeout_in_ms = 1.5",
    ] {
        assert_broken(
            "always",
            &probe_rig(
                "",
                &format!(
                    "    ctx.run_command([\"git\", \"--version\"], {misuse})\n    return Verdict.Pass"
                ),
            ),
            "BROKEN",
        );
    }
    // A timeout of None is no timeout of its own; 2147483647 is the largest one.
    for timeout in ["None", "2147483647"] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!(
                    "    r = ctx.run_command([\"git\", \"--version\"], timeout_in_ms = {timeout})\n    return Verdict.Fail(\"ok %s\" % r.is_ok)"
                ),
            ),
        );
        assert_eq!(verdict(dir.path(), &[]).1, "ok True", "{timeout}");
    }
}
