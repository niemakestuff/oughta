use crate::common;
use crate::helpers::rig::*;
use common::{lock, unlocked, write};

/// The helper the upgrade guide gives for `.oughta/shared/`, which maps the Result of
/// ctx.run_command to a verdict as the former ctx.run_command_as_verdict did.
fn shared_helper() -> String {
    let guide = std::fs::read_to_string(common::root().join("docs/upgrade.md")).unwrap();
    let start = guide
        .find("   def run_as_verdict(")
        .expect("the upgrade guide's run_as_verdict");
    let end = start + guide[start..].find("   ```").unwrap();
    guide[start..end]
        .lines()
        .map(|l| l.strip_prefix("   ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A rig whose probe runs `body` with run_as_verdict loaded from shared/.
fn rig_loading_helper(body: &str) -> String {
    format!(
        "load(\"shared:verdicts.star\", \"run_as_verdict\")\n\n{}",
        probe_rig("", body)
    )
}

#[test]
fn no_run_command_as_verdict() {
    // No Context member judges for the rig: calling the former one is BROKEN when the rig loads,
    // from a probe and from a helper any role can call.
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    return ctx.run_command_as_verdict([\"git\", \"--version\"])",
        ),
        "run_command_as_verdict",
    );
    assert_broken(
        "always",
        "def judge(ctx: Context) -> Verdict:\n    return ctx.run_command_as_verdict([\"git\", \"--version\"])\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return judge(ctx)\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n",
        "run_command_as_verdict",
    );
    // A rig maps the Result itself, here through a helper in shared/ that several rigs can load.
    let body = "    a = run_as_verdict(ctx, [\"git\", \"--version\"])\n    b = run_as_verdict(ctx, [\"git\", \"no-such-subcommand\"])\n    c = run_as_verdict(ctx, [\"no-such-command-oughta\"])\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Fail, c.kind == Verdict.Unknown))";
    let dir = unlocked("always", &rig_loading_helper(body));
    let p = dir.path();
    write(p, ".oughta/shared/verdicts.star", &shared_helper());
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "True True True".into()));
    // Its Fail reason is the exit code and the last 20 non-blank lines of output, as before.
    let failing = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"1..25 | ForEach-Object { 'out' + $_; '' }; [Console]::Error.WriteLine('err1'); exit 3\"]"
    } else {
        "[\"sh\", \"-c\", \"for i in $(seq 1 25); do echo out$i; echo; done; echo err1 >&2; exit 3\"]"
    };
    let body = format!("    return run_as_verdict(ctx, {failing})");
    write(p, ".oughta/rigs/x/rig.star", &rig_loading_helper(&body));
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    let mut expected = "exit code 3:".to_string();
    for i in 7..=25 {
        expected.push_str(&format!("\nout{i}"));
    }
    expected.push_str("\nerr1");
    assert_eq!(verdict(p, &[]), ("FAIL".into(), expected));
}
