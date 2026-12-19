use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_run_command_as_verdict_reason() {
    let failing = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"1..25 | ForEach-Object { 'out' + $_; '' }; [Console]::Error.WriteLine('err1'); exit 3\"]"
    } else {
        "[\"sh\", \"-c\", \"for i in $(seq 1 25); do echo out$i; echo; done; echo err1 >&2; exit 3\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!("    return ctx.run_command_as_verdict({failing})"),
        ),
    );
    let mut expected = "exit code 3:".to_string();
    for i in 7..=25 {
        expected.push_str(&format!("\nout{i}"));
    }
    expected.push_str("\nerr1");
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), expected));
    // Exit code 0 is Pass; a command that can't run is Unknown with the error's message.
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    return ctx.run_command_as_verdict([\"git\", \"--version\"])",
        ),
    );
    assert_eq!(verdict(dir.path(), &[]), ("PASS".into(), "".into()));
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    return ctx.run_command_as_verdict([\"no-such-command-oughta\"])",
        ),
    );
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "UNKNOWN".into(),
            "command `no-such-command-oughta` not found on PATH".into()
        )
    );
}
