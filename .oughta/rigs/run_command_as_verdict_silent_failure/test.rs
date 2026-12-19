use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn run_command_as_verdict_silent_failure() {
    // A command failing with only blank lines of output.
    let silent = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"''; [Console]::Error.WriteLine('  '); exit 4\"]"
    } else {
        "[\"sh\", \"-c\", \"echo; echo '  ' >&2; exit 4\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!("    return ctx.run_command_as_verdict({silent})"),
        ),
    );
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "exit code 4".into())
    );
}
