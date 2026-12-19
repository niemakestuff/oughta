use crate::common;
use std::process::{Command, Stdio};

/// Runs `oughta ARGS` in `dir` with its standard output closed before it writes anything, as
/// `oughta run | head -1` closes it once `head` has its line: (exit code, standard error).
fn closed_output(dir: &std::path::Path, args: &[&str]) -> (i32, String) {
    let mut child = Command::new(common::bin())
        .current_dir(dir)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn closed_output_ends_quietly() {
    let rig = |verdict: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.{verdict}\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        )
    };
    let passing = common::setup("always", &rig("Pass"));
    let failing = common::setup("always", &rig("Fail(\"no\")"));
    for (dir, args, code) in [
        (passing.path(), &["run", "x"][..], 0),
        (failing.path(), &["run", "x"][..], 1),
        (passing.path(), &["run", "x", "--format", "json"][..], 0),
        (failing.path(), &["drill", "x"][..], 1),
        (passing.path(), &["status"][..], 0),
        (passing.path(), &["history", "x"][..], 0),
        (passing.path(), &["help", "agents"][..], 0),
    ] {
        let (got, stderr) = closed_output(dir, args);
        assert_eq!(
            (got, stderr.as_str()),
            (code, ""),
            "oughta {} with its output closed",
            args.join(" ")
        );
    }
}
