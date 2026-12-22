use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{setup, sleep_cmd};
use std::io::Write;
use std::time::{Duration, Instant};

/// What `git hash-object --stdin` prints for `input`.
fn blob_id(input: &str) -> String {
    let mut child = std::process::Command::new("git")
        .args(["hash-object", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn run_command_feeds_standard_input() {
    // The string reaches the program as it is, line endings and all, and is then closed: git
    // reads standard input to its end.
    let body = "    found = []\n    for text in [\"hello\\n\", \"a\\r\\nb \\u00e9\\n\", \"\"]:\n        r = ctx.run_command([\"git\", \"hash-object\", \"--stdin\"], standard_input = text)\n        found.append(r.value.standard_output.strip())\n    closed = ctx.run_command([\"git\", \"hash-object\", \"--stdin\"], standard_input = None)\n    found.append(closed.value.standard_output.strip())\n    return Verdict.Fail(\" \".join(found))";
    let dir = setup("always", &probe_rig("", body));
    let expected = [
        blob_id("hello\n"),
        blob_id("a\r\nb \u{e9}\n"),
        blob_id(""),
        blob_id(""),
    ]
    .join(" ");
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), expected));

    // Input and output larger than any pipe never wait on each other: a program that copies its
    // input to its output as it reads it gets all 3 MB, and its output is capped as usual.
    let copy = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"[Console]::OpenStandardInput().CopyTo([Console]::OpenStandardOutput())\"]"
    } else {
        "[\"cat\"]"
    };
    let body = format!(
        "    r = ctx.run_command({copy}, standard_input = \"0123456789\" * 300000)\n    out = r.value.standard_output\n    return Verdict.Fail(\"%s %d %s\" % (out.splitlines()[0], len(out), out[-6:]))"
    );
    let dir = setup("always", &probe_rig("", &body));
    let started = Instant::now();
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "FAIL",
            "[oughta: 1951424 earlier bytes dropped] 1048616 456789"
        )
    );
    assert!(started.elapsed() < Duration::from_secs(25));

    // A command that exits without reading its input returns as it would without it.
    let body = "    r = ctx.run_command([\"git\", \"--version\"], standard_input = \"x\" * 10000000)\n    return Verdict.Fail(\"%s %d\" % (r.is_ok, r.value.exit_code))";
    let dir = setup("always", &probe_rig("", body));
    let started = Instant::now();
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "True 0".into()));
    assert!(started.elapsed() < Duration::from_secs(20));

    // And one that reads none of it reaches its timeout as it would without it.
    let body = format!(
        "    r = ctx.run_command({}, timeout_in_ms = 1000, standard_input = \"x\" * 10000000)\n    return Verdict.Fail(\"%s %s\" % (r.is_ok, r.error.kind))",
        sleep_cmd(30)
    );
    let dir = setup("always", &probe_rig("", &body));
    let started = Instant::now();
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "False TimedOut".into())
    );
    assert!(started.elapsed() < Duration::from_secs(20));
}
