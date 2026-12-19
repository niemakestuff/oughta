use crate::common;
use crate::helpers::run::*;
use std::time::{Duration, Instant};

#[test]
fn g09_bounded_resources() {
    // An endless Starlark loop is stopped at the deadline.
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 300));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!((v.as_str(), r.as_str()), ("ERROR", "timeout"));
    // Command output and print() keep their last 1 MiB.
    assert_output_keeps_the_last_mib();
}

#[test]
fn g09_cue_drill_and_standard_error_limits() {
    let spin = "    n = 0\n    for i in range(1000000000):\n        n += i\n";
    // A cue gets 1 second.
    let rig = format!(
        "def cue(ctx: CueContext) -> bool:\n{spin}    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    let start = Instant::now();
    let (code, v, r) = verdict_of(dir.path());
    assert_eq!((code, v.as_str()), (1, "ERROR"));
    assert!(r.starts_with("E0420: the cue for x took over 1s"), "{r}");
    assert!(start.elapsed() < Duration::from_secs(20));
    // A drill gets 5 seconds, whatever the probe's own limit.
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n{spin}    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 600000).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    );
    let dir = common::unlocked("always", &rig);
    let start = Instant::now();
    let (code, v) = common::json(dir.path(), &["drill", "--drift", "MISSING"]);
    assert_eq!(code, 1);
    assert_eq!(
        (
            v["oughts"][0]["drill"].as_str(),
            v["oughts"][0]["reason"].as_str()
        ),
        (Some("ERROR"), Some("drill timeout"))
    );
    assert!(start.elapsed() < Duration::from_secs(20));
    // Standard error keeps its last 1 MiB, like standard output.
    let big = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"[Console]::Error.Write('x' * 3000000 + 'END')\"]"
    } else {
        "[\"sh\", \"-c\", \"head -c 3000000 /dev/zero | tr '\\\\0' x >&2; printf END >&2\"]"
    };
    let body = format!(
        "    err = ctx.run_command({big}).value.standard_error\n    return Verdict.Fail(\"%d %s %s\" % (len(err), err.endswith(\"END\"), err.startswith(\"[oughta: \")))"
    );
    let dir = setup("always", &probe_rig("", &body, 30000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "FAIL", "{r}");
    let parts: Vec<&str> = r.split(' ').collect();
    let len: usize = parts[0].parse().unwrap();
    assert!((1024 * 1024..=1024 * 1024 + 64).contains(&len), "{r}");
    assert_eq!(&parts[1..], ["True", "True"], "{r}");
}
