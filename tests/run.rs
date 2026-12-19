//! `oughta run`: verdict mapping, execution guarantees and state (G1–G10, G17–G21).

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{lock, oughta, read, sleep_cmd, write};
use serde_json::Value;

/// A project with one ought `x` (`when` as given) whose rig is `rig`, locked.
fn setup(when: &str, rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        &format!("intent: t\nx:\n  intent: X.\n  when: {when}\n"),
    );
    write(p, ".oughta/rigs/x/rig.star", rig);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// A rig whose probe has `body` (indented by four spaces already) and `timeout_in_ms`.
fn probe_rig(params: &str, body: &str, timeout_ms: u64) -> String {
    format!(
        "def probe(ctx: Context{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {timeout_ms})\n"
    )
}

/// `oughta run ARGS --format json`: exit code and the rows by name.
fn run(p: &Path, args: &[&str]) -> (i32, serde_json::Map<String, Value>) {
    let out = oughta(p)
        .arg("run")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let code = out.status.code().unwrap_or(-1);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    (code, rows)
}

fn verdict_of(p: &Path) -> (i32, String, String) {
    let (code, rows) = run(p, &[]);
    let x = &rows["x"];
    (
        code,
        x["verdict"].as_str().unwrap_or("").to_string(),
        x["reason"].as_str().unwrap_or("").to_string(),
    )
}

#[test]
fn returned_values_map_to_verdicts() {
    let cases = [
        ("    return Verdict.Pass", 0, "PASS", ""),
        ("    return Verdict.Fail(\"too big\")", 1, "FAIL", "too big"),
        (
            "    return Verdict.Unknown(\"offline\")",
            1,
            "UNKNOWN",
            "offline",
        ),
        ("    fail(\"boom\")", 1, "ERROR", "boom"),
        (
            "    return Verdict.Fail(\"\")",
            1,
            "ERROR",
            "non-empty reason",
        ),
        (
            "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(r.value.standard_output)",
            1,
            "ERROR",
            "value",
        ),
    ];
    for (body, code, verdict, reason) in cases {
        let dir = setup("always", &probe_rig("", body, 3000));
        let (c, v, r) = verdict_of(dir.path());
        assert_eq!((c, v.as_str()), (code, verdict), "{body}: {r}");
        assert!(r.contains(reason), "{body}: {r}");
    }
}

#[test]
fn g02_verdicts_come_from_completed_readings() {
    let body = format!(
        "    ctx.run_command({})\n    return Verdict.Pass",
        sleep_cmd(30)
    );
    let dir = setup("always", &probe_rig("", &body, 500));
    let start = Instant::now();
    let (code, v, r) = verdict_of(dir.path());
    assert_eq!((code, v.as_str(), r.as_str()), (1, "ERROR", "timeout"));
    assert!(start.elapsed() < Duration::from_secs(20));
    // A probe that crashes after its side effects, reads the value of an Err, or loops in pure
    // Starlark past its limit: ERROR, and nothing it wrote is kept.
    for (body, timeout, reason) in [
        (
            "    ctx.write_store(1)\n    ctx.run_command([\"git\", \"--version\"])\n    fail(\"boom\")",
            10000,
            "boom",
        ),
        (
            "    ctx.write_store(1)\n    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Pass if r.value.exit_code == 0 else Verdict.Pass",
            10000,
            "value",
        ),
        (
            "    ctx.write_store(1)\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass",
            500,
            "timeout",
        ),
    ] {
        let dir = setup("always", &probe_rig("[int]", body, timeout));
        let (code, v, r) = verdict_of(dir.path());
        assert_eq!((code, v.as_str()), (1, "ERROR"), "{body}: {r}");
        assert!(r.contains(reason), "{body}: {r}");
        assert!(
            !dir.path().join(".oughta/rigs/x/state/store.json").exists(),
            "{body}"
        );
    }
}

#[test]
fn g09_bounded_resources() {
    // An endless Starlark loop is stopped at the deadline.
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 300));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!((v.as_str(), r.as_str()), ("ERROR", "timeout"));
    // Command output and print() keep their last 1 MiB.
    let big = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"[Console]::Out.Write('x' * 3000000 + 'END')\"]"
    } else {
        "[\"sh\", \"-c\", \"head -c 3000000 /dev/zero | tr '\\\\0' x; printf END\"]"
    };
    let body = format!(
        "    out = ctx.run_command({big}).value.standard_output\n    print(\"y\" * 2000000)\n    return Verdict.Fail(\"%d %s|%s\" % (len(out), out.endswith(\"END\"), out.splitlines()[0]))"
    );
    let dir = setup("always", &probe_rig("", &body, 30000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "FAIL");
    let (counts, marker) = r.split_once('|').unwrap();
    let parts: Vec<&str> = counts.split(' ').collect();
    let len: usize = parts[0].parse().unwrap();
    assert_eq!(parts[1], "True", "{r}");
    // The last 1 MiB, under a first line saying how much was dropped.
    assert_eq!(len, 1024 * 1024 + marker.len() + 1, "{r}");
    assert_dropped_marker(marker);
    let printed = read(dir.path(), ".oughta/rigs/x/state/last.output");
    let (marker, rest) = printed.split_once('\n').unwrap();
    assert_dropped_marker(marker);
    assert_eq!(rest.len(), 1024 * 1024, "{marker}");
}

/// `[oughta: N earlier bytes dropped]`, N a number.
fn assert_dropped_marker(line: &str) {
    let n = line
        .strip_prefix("[oughta: ")
        .and_then(|l| l.strip_suffix(" earlier bytes dropped]"))
        .unwrap_or_else(|| panic!("{line}"));
    assert!(n.parse::<u64>().is_ok_and(|n| n > 0), "{line}");
}

#[test]
fn g09_cue_drill_and_standard_error_limits() {
    let spin = "    n = 0\n    for i in range(1000000000):\n        n += i\n";
    // A cue gets 1 second.
    let rig = format!(
        "def cue(ctx: Context) -> bool:\n{spin}    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    let start = Instant::now();
    let (code, v, r) = verdict_of(dir.path());
    assert_eq!((code, v.as_str()), (1, "ERROR"));
    assert!(r.starts_with("E0420: the cue for x took over 1s"), "{r}");
    assert!(start.elapsed() < Duration::from_secs(20));
    // A drill gets 5 seconds, whatever the probe's own limit.
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n{spin}    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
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

#[test]
fn g21_missing_command_fails_loudly() {
    let body = "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Unknown(r.error.kind + \": \" + r.error.message)";
    let dir = setup("always", &probe_rig("", body, 3000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "UNKNOWN");
    assert!(
        r.starts_with("NotFound: ") && r.contains("no-such-command-oughta"),
        "{r}"
    );
    // run_command_as_verdict: exit 0 → Pass, non-zero → Fail, Err → Unknown.
    let body = "    a = ctx.run_command_as_verdict([\"git\", \"--version\"])\n    b = ctx.run_command_as_verdict([\"git\", \"no-such-subcommand\"])\n    c = ctx.run_command_as_verdict([\"no-such-command-oughta\"])\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Fail, c.kind == Verdict.Unknown))";
    let dir = setup("always", &probe_rig("", body, 10000));
    let (_, _, r) = verdict_of(dir.path());
    assert_eq!(r, "True True True");
}

#[test]
fn g06_minimal_environment() {
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let body = format!(
        "    out = ctx.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s\" % (\"OUGHTA_FOO=bar\" in out, \"OUGHTA_SECRET\" in out, \"OUGHTA_IS_RUNNING=\" in out))"
    );
    let dir = setup("always", &probe_rig(", OUGHTA_FOO: str", &body, 10000));
    let out = oughta(dir.path())
        .args(["run", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .env("OUGHTA_SECRET", "s")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["reason"], "True False True");
    // A required variable that isn't set is ERROR naming it; a default is used otherwise.
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "ERROR");
    assert!(r.contains("OUGHTA_FOO"), "{r}");
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_FOO: str = \"dflt\"",
            "    return Verdict.Fail(OUGHTA_FOO)",
            3000,
        ),
    );
    assert_eq!(verdict_of(dir.path()).2, "dflt");
}

#[test]
fn g07_no_processes_outlive_the_run() {
    let start = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"$p = Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 300'; Set-Content -Path pid.txt -Value $p.Id\"]"
    } else {
        "[\"sh\", \"-c\", \"sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"]"
    };
    let body = format!("    ctx.run_command({start})\n    return Verdict.Pass");
    // Two PowerShell starts can take over 30 s on a busy CI runner.
    let dir = setup("always", &probe_rig("", &body, 120000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(!pid.is_empty());
    std::thread::sleep(Duration::from_millis(300));
    let alive = if cfg!(windows) {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).contains(&pid)
    } else {
        // A zombie is dead too: under `oughta run` on Linux, the killed process waits as a
        // child of the outer oughta (its subreaper) until that run ends.
        let out = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&out.stdout);
        !state.trim().is_empty() && !state.trim().starts_with('Z')
    };
    assert!(!alive, "process {pid} outlived the run");
}

/// Whether process `pid` is running (a zombie is dead too).
#[cfg(target_os = "linux")]
fn running(pid: &str) -> bool {
    let out = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&out.stdout);
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

// Only Linux promises this: there oughta is a child subreaper. On macOS a process that leaves its
// group can outlive the run (a known gap); on Windows the Job Object holds it.
#[cfg(target_os = "linux")]
#[test]
fn g07_escaped_descendants_killed_on_linux() {
    // setsid puts sleep in a new session and process group, out of reach of a group kill.
    let body = "    ctx.run_command([\"sh\", \"-c\", \"setsid sleep 300 > /dev/null 2>&1 & echo $! > pid.txt\"])
    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 30000));
    let (code, _, r) = verdict_of(dir.path());
    assert_eq!(code, 0, "{r}");
    let pid = read(dir.path(), "pid.txt").trim().to_string();
    assert!(pid.parse::<u32>().is_ok(), "{pid}");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !running(&pid),
        "process {pid} left its group and outlived the run"
    );
}

/// A Starlark call that appends a line to `path` (relative to the project root).
fn touch(path: &str) -> String {
    if cfg!(windows) {
        let path = path.replace('/', "\\\\");
        format!("ctx.run_command([\"cmd\", \"/c\", \"echo x>> {path}\"])")
    } else {
        format!("ctx.run_command([\"sh\", \"-c\", \"echo x >> {path}\"])")
    }
}

#[test]
fn g05_readings_cant_change_the_boundary() {
    // x touches one file; y doesn't; z's cue says not now.
    let skip = "def cue(ctx: Context) -> bool:\n    return False\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    for path in [
        "oughts/touched.txt",
        ".oughta/oughta.lock",
        ".oughta/rigs/y/touched.star",
        ".oughta/shared/touched.star",
        ".oughta/audits/touched.yaml",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\nz:\n  intent: Z.\n  when: never\n",
        );
        let body = format!("    {}\n    return Verdict.Pass", touch(path));
        write(p, ".oughta/rigs/x/rig.star", &probe_rig("", &body, 10000));
        write(p, ".oughta/rigs/y/rig.star", common::PASSING_RIG);
        write(p, ".oughta/rigs/z/rig.star", skip);
        assert_eq!(lock(p, &[]).0, 0);
        let (code, rows) = run(p, &[]);
        assert_eq!(code, 1, "{path}");
        for name in ["x", "y", "z"] {
            assert_eq!(
                (
                    rows[name]["verdict"].as_str(),
                    rows[name]["reason"].as_str()
                ),
                (Some("ERROR"), Some("boundary modified during the run")),
                "{path}: {name}"
            );
            assert!(
                !p.join(format!(".oughta/rigs/{name}/state/last.json"))
                    .exists(),
                "{path}: {name} recorded"
            );
        }
    }
    // drill's fallback reading, and lock's drill cases, likewise.
    let body = format!(
        "    {}\n    return Verdict.Pass",
        touch("oughts/touched.txt")
    );
    let dir = setup("always", &probe_rig("", &body, 10000));
    let p = dir.path();
    let (code, v) = common::json(p, &["drill"]);
    assert_eq!(code, 1);
    assert_eq!(
        (
            v["oughts"][0]["verdict"].as_str(),
            v["oughts"][0]["reason"].as_str()
        ),
        (Some("ERROR"), Some("boundary modified during the run"))
    );
    assert!(!p.join(".oughta/rigs/x/state/last.json").exists());
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    {}\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        touch("oughts/touched2.txt")
    );
    write(p, ".oughta/rigs/x/rig.star", &rig);
    let before = read(p, ".oughta/oughta.lock");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("Nothing was locked"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}

#[test]
fn g10_run_refuses_inside_a_rig_of_the_same_project() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    for cmd in ["run", "drill", "lock"] {
        let out = oughta(dir.path())
            .arg(cmd)
            .env("OUGHTA_IS_RUNNING", dir.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0103"));
    }
    // A load loop is BROKEN.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"lib/a.star\", \"A\")\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = 1\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/a.star\", \"A\")\nB = 1\n",
    );
    assert_eq!(common::drift_of(p, "x"), "BROKEN");
}

/// G10 holds in a project whose path isn't valid Unicode, as a Linux folder named in Latin-1
/// is: rigs are told the project's path as it is, not a lossy copy that names no folder. macOS
/// file systems take only Unicode names, so there's no such project there.
#[cfg(not(target_os = "macos"))]
#[test]
fn g10_refused_in_a_project_whose_path_isnt_unicode() {
    #[cfg(windows)]
    let name: std::ffi::OsString =
        std::os::windows::ffi::OsStringExt::from_wide(&[u16::from(b'p'), 0xD800]);
    #[cfg(unix)]
    let name: std::ffi::OsString =
        <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"p\xff").to_os_string();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(name);
    if std::fs::create_dir(&p).is_err() {
        eprintln!("this file system only takes Unicode names; skipped");
        return;
    }
    oughta(&p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    write(
        &p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    // The nested drill must be refused (E0103), whatever its exit code.
    write(
        &p,
        ".oughta/rigs/x/rig.star",
        &probe_rig(
            ", OUGHTA_BIN: str",
            "    r = ctx.run_command([OUGHTA_BIN, \"drill\"])\n    if not r.is_ok:\n        return Verdict.Unknown(r.error.message)\n    if \"E0103\" in r.value.standard_error:\n        return Verdict.Pass\n    return Verdict.Fail(r.value.standard_output + r.value.standard_error)",
            30000,
        ),
    );
    let (code, text) = lock(&p, &["x"]);
    assert_eq!(code, 0, "{text}");
    let out = oughta(&p)
        .args(["run", "--format", "json"])
        .env("OUGHTA_BIN", common::bin())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "PASS", "{v}");
}

#[test]
fn g19_probe_output_not_in_git() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    std::fs::remove_file(dir.path().join(".oughta/.gitignore")).unwrap();
    for cmd in ["run", "drill"] {
        let out = oughta(dir.path()).arg(cmd).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{cmd}");
        assert!(
            String::from_utf8_lossy(&out.stderr).starts_with("E0702"),
            "{cmd}"
        );
        assert!(
            !dir.path().join(".oughta/rigs/x/state").exists(),
            "{cmd} wrote state"
        );
    }
}

#[test]
fn g20_exit_zero_means_verified() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    let p = dir.path();
    assert_eq!(run(p, &[]).0, 0);
    // A MISSING ought that passes still exits 1.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &probe_rig("", "    return Verdict.Pass", 3000),
    );
    let (code, rows) = run(p, &["--drift", "MISSING"]);
    assert_eq!((code, rows["y"]["verdict"].as_str()), (1, Some("PASS")));
    // Not eligible: reported with how to run it anyway.
    let out = oughta(p).arg("run").output().unwrap();
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("To run it anyway: oughta run y --skip-cue --drift MISSING")
    );
    // --drift rejects what can't run.
    let out = oughta(p)
        .args(["run", "--drift", "BROKEN"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0106"));
    // Nothing that counts: 0, unless targets were given.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nwip: true\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    lock(p, &[]);
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing checked"));
    let out = oughta(p).args(["run", "x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing checked: all targets are WIP"));
    // drill: DRILL PASS with drift OK exits 0; DRILL FAIL exits 1; a MISSING ought whose drill
    // passes still exits 1.
    let drilled = |cases: &str| {
        format!(
            "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
        )
    };
    let dir = setup("always", &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"));
    let p = dir.path();
    let (code, v) = common::json(p, &["drill"]);
    assert_eq!(
        (code, v["oughts"][0]["drill"].as_str()),
        (0, Some("DRILL PASS"))
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drilled("[(1, Verdict.Fail), (2, Verdict.Pass)]"),
    );
    let (code, v) = common::json(p, &["drill", "--drift", "MODIFIED"]);
    assert_eq!(
        (code, v["oughts"][0]["drill"].as_str()),
        (1, Some("DRILL FAIL"))
    );
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"),
    );
    write(
        p,
        ".oughta/rigs/y/rig.star",
        &drilled("[(1, Verdict.Pass), (2, Verdict.Fail)]"),
    );
    let (code, v) = common::json(p, &["drill", "--drift", "MISSING"]);
    assert_eq!(code, 1);
    for row in v["oughts"].as_array().unwrap() {
        assert_eq!(row["drill"], "DRILL PASS", "{row}");
    }
}

const COUNTER_CUE: &str = "def cue(ctx: Context[int]) -> bool:\n    n = ctx.read_store()\n    ctx.write_store((n or 0) + 1)\n    return n == None or n % 2 == 0\n";

#[test]
fn g01_failure_stays_visible() {
    // The cue fires on every other run: the store counts runs (None, 1, 2 …; fires when even).
    let rig = format!(
        "{COUNTER_CUE}\ndef probe(ctx: Context[int], OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    );
    let dir = setup("on every other run", &rig);
    let p = dir.path();
    let go = |v: &str| {
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        let j: Value = serde_json::from_slice(&out.stdout).unwrap();
        (out.status.code().unwrap(), j["oughts"][0].clone())
    };
    let (code, row) = go("fail");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (1, Some("read"), Some("FAIL"))
    );
    // Skipped: the FAIL stays and counts.
    let (code, row) = go("pass");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (1, Some("skipped"), Some("FAIL"))
    );
    let (code, _) = go("pass");
    assert_eq!(code, 0);
    let (code, row) = go("fail");
    assert_eq!(
        (code, row["result"].as_str(), row["verdict"].as_str()),
        (0, Some("skipped"), Some("PASS"))
    );
    // A changed rig starts fresh: its store and last verdict no longer count.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{rig}# changed
"
        ),
    );
    lock(p, &["x"]);
    let (code, row) = go("pass");
    assert_eq!((code, row["result"].as_str()), (0, Some("read")));
    // A skip with no verdict under the current rig counts as not passing.
    std::fs::remove_file(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let human = oughta(p)
        .arg("run")
        .env("OUGHTA_V", "pass")
        .output()
        .unwrap();
    assert_eq!(human.status.code(), Some(1));
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.contains("cue skipped") && text.contains("oughta run x --skip-cue"),
        "{text}"
    );
}

#[test]
fn g01_error_and_unknown_stay_visible() {
    // The cue fires only when OUGHTA_FIRE is yes, so each run reads or skips on demand.
    let rig = "def cue(ctx: Context, OUGHTA_FIRE: str) -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: Context, OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"error\":\n        fail(\"boom\")\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(\"offline\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    for (v, verdict) in [("error", "ERROR"), ("unknown", "UNKNOWN")] {
        let dir = setup("when asked", rig);
        let p = dir.path();
        let go = |fire: &str, v: &str| {
            let out = oughta(p)
                .args(["run", "--format", "json"])
                .env("OUGHTA_FIRE", fire)
                .env("OUGHTA_V", v)
                .output()
                .unwrap();
            let j: Value = serde_json::from_slice(&out.stdout).unwrap();
            let row = &j["oughts"][0];
            (
                out.status.code().unwrap(),
                row["result"].as_str().unwrap_or("").to_string(),
                row["verdict"].as_str().unwrap_or("").to_string(),
            )
        };
        assert_eq!(go("yes", v), (1, "read".into(), verdict.into()));
        // Skipped, with a probe that would now pass: the last verdict stays and counts.
        assert_eq!(go("no", "pass"), (1, "skipped".into(), verdict.into()));
        assert_eq!(go("no", "pass"), (1, "skipped".into(), verdict.into()));
        // Only a new reading clears it.
        assert_eq!(go("yes", "pass"), (0, "read".into(), "PASS".into()));
        assert_eq!(go("no", v), (0, "skipped".into(), "PASS".into()));
    }
}

#[test]
fn g04_store_advances_only_when_it_should() {
    let rig = format!(
        "{COUNTER_CUE}\ndef probe(ctx: Context[int], OUGHTA_V: str) -> Verdict:\n    if OUGHTA_V == \"unknown\":\n        return Verdict.Unknown(\"offline\")\n    return Verdict.Fail(\"store was %d\" % (ctx.read_store() or 0))\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    );
    let dir = setup("on every other run", &rig);
    let p = dir.path();
    let go = |v: &str| {
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        let j: Value = serde_json::from_slice(&out.stdout).unwrap();
        j["oughts"][0].clone()
    };
    // UNKNOWN: the cue's write is discarded, so the next cue sees None again and fires.
    assert_eq!(go("unknown")["verdict"], "UNKNOWN");
    assert!(!p.join(".oughta/rigs/x/state/store.json").exists());
    let row = go("fail");
    assert_eq!(
        (row["result"].as_str(), row["reason"].as_str()),
        (Some("read"), Some("store was 1"))
    );
    // FAIL kept the store (1); this cue sees 1 and skips, and SKIPPED keeps its write (2).
    assert_eq!(go("fail")["result"], "skipped");
    assert_eq!(go("fail")["reason"], "store was 3");
}

#[test]
fn g04_store_kept_on_pass_dropped_on_error_and_in_drills() {
    // Every reading adds one to the store; the drill probe writes its case number.
    let rig = "def probe(ctx: Context[int], OUGHTA_V: str) -> Verdict:\n    n = ctx.read_store() or 0\n    ctx.write_store(n + 1)\n    if OUGHTA_V == \"error\":\n        fail(\"boom\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"store was %d\" % n)\n\ndef case(ctx: Context[int], param: int) -> Verdict:\n    ctx.write_store(100 + param)\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = setup("always", rig);
    let p = dir.path();
    let store = || std::fs::read_to_string(p.join(".oughta/rigs/x/state/store.json")).ok();
    // Locking ran the drill cases: they left no store.
    assert_eq!(store(), None);
    let go = |v: &str| {
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        let j: Value = serde_json::from_slice(&out.stdout).unwrap();
        j["oughts"][0].clone()
    };
    // PASS keeps the write.
    assert_eq!(go("pass")["verdict"], "PASS");
    let kept = store().expect("PASS keeps the store");
    // ERROR drops it, even after write_store.
    assert_eq!(go("error")["verdict"], "ERROR");
    assert_eq!(store().as_deref(), Some(kept.as_str()));
    // Drill probes never keep theirs.
    let out = oughta(p).arg("drill").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(store().as_deref(), Some(kept.as_str()));
    assert_eq!(go("fail")["reason"], "store was 1");
}

#[test]
fn g18_corrupt_history_harmless() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass", 3000));
    let p = dir.path();
    run(p, &[]);
    let hist = p.join(".oughta/rigs/x/state/history.jsonl");
    let mut text = std::fs::read_to_string(&hist).unwrap();
    text.push_str("{\"verdict\": \"PA");
    std::fs::write(&hist, text).unwrap();
    let out = oughta(p).arg("history").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("skipped unreadable line 2"));
    // A line cut inside a character spoils only that line.
    let mut bytes = std::fs::read(&hist).unwrap();
    bytes.extend_from_slice(b"\n{\"verdict\":\"FAIL\",\"reason\":\"caf\xc3");
    std::fs::write(&hist, bytes).unwrap();
    let out = oughta(p).arg("history").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("skipped unreadable line 3"));
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("✓ PASS"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    // A damaged last.json means no previous verdict.
    write(p, ".oughta/rigs/x/state/last.json", "{ broken");
    let s = common::status_json(p);
    assert_eq!(s["x"]["verdict"], Value::Null);
    assert_eq!(run(p, &[]).0, 0);
}

#[test]
fn g17_concurrent_runs_safe() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..6 {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  when: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &probe_rig(
                "",
                &format!(
                    "    ctx.write_store((ctx.read_store() or 0) + 1)\n    ctx.run_command({})\n    return Verdict.Pass",
                    sleep_cmd(1)
                ),
                30000,
            )
            .replace("ctx: Context", "ctx: Context[int]"),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(run(p, &[]).0, 0);
    // A run that finds an ought busy shows its last verdict instead of waiting.
    let a = oughta(p).arg("run").spawn_handle();
    let b = oughta(p).args(["run", "o0", "o1", "o2"]).spawn_handle();
    let (a, b) = (a.join().unwrap(), b.join().unwrap());
    assert_eq!((a, b), (0, 0));
    // Every state file is whole.
    for n in 0..6 {
        for line in read(p, &format!(".oughta/rigs/o{n}/state/history.jsonl")).lines() {
            serde_json::from_str::<Value>(line).unwrap();
        }
        for file in ["last.json", "store.json"] {
            let text = read(p, &format!(".oughta/rigs/o{n}/state/{file}"));
            serde_json::from_str::<Value>(&text).unwrap_or_else(|e| panic!("o{n} {file}: {e}"));
        }
    }
}

#[test]
fn g17_busy_oughts_never_block() {
    // slow sleeps for OUGHTA_SECS seconds; quick passes at once.
    let sleep = if cfg!(windows) {
        "[\"ping\", \"-n\", str(int(OUGHTA_SECS) + 1), \"127.0.0.1\"]"
    } else {
        "[\"sleep\", OUGHTA_SECS]"
    };
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nslow:\n  intent: S.\n  when: always\nquick:\n  intent: Q.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        &probe_rig(
            ", OUGHTA_SECS: str = \"0\"",
            &format!("    ctx.run_command({sleep})\n    return Verdict.Pass"),
            60000,
        ),
    );
    write(p, ".oughta/rigs/quick/rig.star", common::PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(run(p, &[]).0, 0);
    // a holds slow for 20 seconds; b, started once a is reading it, doesn't wait for it.
    let a = oughta(p)
        .args(["run", "slow"])
        .env("OUGHTA_SECS", "20")
        .spawn_handle();
    std::thread::sleep(Duration::from_millis(3000));
    let (code, rows) = run(p, &[]);
    // b returned while a still held slow: it didn't wait for it. (No time limit: a
    // loaded machine can make b itself slow.)
    assert!(!a.is_finished(), "b returned only after a ended");
    assert_eq!(code, 0);
    assert_eq!(
        (
            rows["slow"]["result"].as_str(),
            rows["slow"]["verdict"].as_str()
        ),
        (Some("busy"), Some("PASS"))
    );
    assert_eq!(rows["quick"]["result"], "read");
    assert_eq!(a.join().unwrap(), 0);
}

trait SpawnHandle {
    fn spawn_handle(self) -> std::thread::JoinHandle<i32>;
}

impl SpawnHandle for &mut assert_cmd::Command {
    fn spawn_handle(self) -> std::thread::JoinHandle<i32> {
        let mut cmd = std::mem::replace(self, assert_cmd::Command::new("true"));
        std::thread::spawn(move || cmd.output().unwrap().status.code().unwrap())
    }
}

#[test]
fn g03_order_independent_context() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..4 {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  when: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &probe_rig(
                "",
                "    return Verdict.Fail(str(ctx.current_time.unix_time_in_ms))",
                3000,
            ),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    lock(p, &[]);
    let (_, rows) = run(p, &[]);
    let times: std::collections::BTreeSet<&str> = rows
        .values()
        .map(|r| r["reason"].as_str().unwrap())
        .collect();
    assert_eq!(times.len(), 1, "{times:?}");
}

/// Starlark, indented by `indent`, that waits up to a minute for the file `name` (an expression)
/// to exist, checking every second.
fn wait_for(name: &str, indent: &str) -> String {
    format!(
        "{indent}for i in range(60):\n{indent}    if ctx.read_file({name}).is_ok:\n{indent}        break\n{indent}    ctx.run_command({})\n",
        sleep_cmd(1)
    )
}

#[test]
fn g03_created_contexts_dont_depend_on_order() {
    // a and b each look at the other through create_ctx_for_rig, then count their own readings
    // in their store and write a marker. The one OUGHTA_FIRST doesn't name waits for the other's
    // marker first, so it looks after the other's reading is done.
    let rig = format!(
        "def probe(ctx: Context[int], OUGHTA_FIRST: str) -> Verdict:\n    other = \"b\" if ctx.ought_name == \"a\" else \"a\"\n    if OUGHTA_FIRST == other:\n{}        if not ctx.read_file(other + \".done\").is_ok:\n            return Verdict.Unknown(\"the other never finished\")\n        ctx.run_command({})\n    o = ctx.create_ctx_for_rig(other)\n    p = o.previous_reading\n    seen = \"none\" if p == None else (\"fail\" if p.verdict_kind == Verdict.Fail else \"other\")\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    {}\n    return Verdict.Fail(\"%s %s\" % (seen, o.read_store()))\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 120000)\n",
        wait_for("other + \".done\"", "        "),
        sleep_cmd(1),
        touch_marker()
    );
    // Each order in its own project, with the spec listing the first one first.
    let project = |first: &str, second: &str| {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            &format!(
                "intent: t\n{first}:\n  intent: X.\n  when: always\n{second}:\n  intent: Y.\n  when: always\n"
            ),
        );
        write(p, &format!(".oughta/rigs/{first}/rig.star"), &rig);
        write(p, &format!(".oughta/rigs/{second}/rig.star"), &rig);
        assert_eq!(lock(p, &[]).0, 0);
        dir
    };
    let ab = project("a", "b");
    let ba = project("b", "a");
    let go = |p: &Path, first: &str| {
        for marker in ["a.done", "b.done"] {
            let _ = std::fs::remove_file(p.join(marker));
        }
        let out = oughta(p)
            .args(["run", "--format", "json"])
            .env("OUGHTA_FIRST", first)
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut seen = std::collections::BTreeMap::new();
        for row in v["oughts"].as_array().unwrap() {
            seen.insert(
                row["name"].as_str().unwrap().to_string(),
                row["reason"].as_str().unwrap().to_string(),
            );
        }
        seen
    };
    for expected in ["none None", "fail 1", "fail 2"] {
        let one = go(ab.path(), "a");
        let other = go(ba.path(), "b");
        assert_eq!(one, other, "the order changed what the rigs saw");
        assert_eq!(one["a"], expected, "{one:?}");
        assert_eq!(one["b"], expected, "{one:?}");
    }
}

/// x counts its readings in its store and fails; `look`'s probe, after `wait` (Starlark,
/// indented), reports what a context created for `other` saw: `fail N` after x's N-th reading.
fn counting_and_looking(wait: &str, other: &str) -> (String, String) {
    let x = probe_rig(
        "[int]",
        "    ctx.write_store((ctx.read_store() or 0) + 1)\n    return Verdict.Fail(\"x fails\")",
        30000,
    );
    let look = probe_rig(
        "",
        &format!(
            "{wait}    o = ctx.create_ctx_for_rig(\"{other}\")\n    p = o.previous_reading\n    seen = \"none\" if p == None else (\"fail\" if p.verdict_kind == Verdict.Fail else \"other\")\n    return Verdict.Fail(\"%s %s\" % (seen, o.read_store()))"
        ),
        120000,
    );
    (x, look)
}

#[test]
fn g03_targeted_run_sees_other_oughts_as_a_full_run_does() {
    // look_x and look_m are read alone, then with everything; x and m aren't targeted.
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for name in ["x", "m", "look_x", "look_m"] {
        spec.push_str(&format!("{name}:\n  intent: {name}.\n  when: always\n"));
    }
    write(p, "oughts/t.yaml", &spec);
    let (x, look_x) = counting_and_looking("", "x");
    let (_, look_m) = counting_and_looking("", "m");
    write(p, ".oughta/rigs/x/rig.star", &x);
    write(p, ".oughta/rigs/m/rig.star", &x);
    write(p, ".oughta/rigs/look_x/rig.star", &look_x);
    write(p, ".oughta/rigs/look_m/rig.star", &look_m);
    assert_eq!(lock(p, &[]).0, 0);
    write(p, ".oughta/rigs/m/rig.star", &format!("{x}# changed\n"));
    run(p, &[]);
    let seen = |rows: &serde_json::Map<String, Value>| {
        ["look_x", "look_m"].map(|n| {
            (
                rows[n]["verdict"].as_str().unwrap().to_string(),
                rows[n]["reason"].as_str().unwrap().to_string(),
            )
        })
    };
    let targeted = seen(&run(p, &["look_x", "look_m"]).1);
    let full = seen(&run(p, &[]).1);
    assert_eq!(targeted, full, "targets saw other oughts differently");
    // x's previous reading and store from the first run, and m's drift.
    assert_eq!(targeted[0], ("FAIL".into(), "fail 1".into()));
    assert_eq!(targeted[1].0, "ERROR");
    assert!(targeted[1].1.contains("drift MODIFIED"), "{targeted:?}");
    // The full run read x again.
    assert_eq!(run(p, &["look_x"]).1["look_x"]["reason"], "fail 2");
}

#[test]
fn g03_created_context_drift_doesnt_depend_on_the_caller() {
    // slow's rig runs until the 5-second limit, so it's BROKEN. Working that out takes longer
    // than hasty's 1-second limit, but it isn't hasty's work: both see the same, whichever asks
    // first, and whether or not slow is read too.
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from(
        "intent: t
",
    );
    for name in ["slow", "hasty", "patient"] {
        spec.push_str(&format!(
            "{name}:
  intent: {name}.
  when: always
"
        ));
    }
    write(p, "oughts/t.yaml", &spec);
    let look = "    ctx.create_ctx_for_rig(\"slow\")
    return Verdict.Pass";
    write(p, ".oughta/rigs/slow/rig.star", &probe_rig("", look, 1000));
    write(p, ".oughta/rigs/hasty/rig.star", &probe_rig("", look, 1000));
    write(
        p,
        ".oughta/rigs/patient/rig.star",
        &probe_rig("", look, 30000),
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:
    n = 0
    for _ in range(100000):
        for _ in range(100000):
            n += 1
    return Rig()
",
    );
    let targets: [&[&str]; 4] = [
        &["hasty", "patient"],
        &["patient", "hasty"],
        &["hasty"],
        &[],
    ];
    for targets in targets {
        let (_, rows) = run(p, targets);
        for name in targets.iter().copied().chain(["hasty"]) {
            assert_eq!(rows[name]["verdict"], "ERROR", "{targets:?}: {rows:?}");
            let reason = rows[name]["reason"].as_str().unwrap();
            assert!(
                reason.contains("`slow` has drift BROKEN"),
                "{targets:?}: {rows:?}"
            );
        }
    }
}

#[test]
fn g03_created_contexts_ignore_concurrent_runs() {
    // look writes look.done, then waits for x.finished before creating a context for x. While it
    // waits, another run reads x.
    let wait = format!(
        "    {}\n{}",
        touch_marker(),
        wait_for("\"x.finished\"", "    ")
    );
    let (x, look) = counting_and_looking(&wait, "x");
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nlook:\n  intent: Look.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", &x);
    write(p, ".oughta/rigs/look/rig.star", &look);
    assert_eq!(lock(p, &[]).0, 0);
    run(p, &["x"]);
    let looking = {
        let p = p.to_path_buf();
        std::thread::spawn(move || run(&p, &["look"]).1)
    };
    let start = Instant::now();
    while !p.join("look.done").exists() {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "look never started"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    run(p, &["x"]);
    write(p, "x.finished", "");
    let rows = looking.join().unwrap();
    assert_eq!(
        rows["look"]["reason"], "fail 1",
        "x as of the start of the run, not the other run's reading: {rows:?}"
    );
}

/// Starlark that writes the marker file `NAME.done` for the ought it runs for.
fn touch_marker() -> String {
    "ctx.run_command([\"git\", \"config\", \"--file\", ctx.ought_name + \".done\", \"a.b\", \"c\"])"
        .to_string()
}

/// A locked project whose ought x was read once, with a cue and a probe that write the store and
/// a probe that sleeps for 30 seconds when OUGHTA_SLEEP is yes; and its state files after that
/// reading.
fn interrupted_setup() -> (tempfile::TempDir, Vec<Option<String>>) {
    let rig = format!(
        "def cue(ctx: Context[int]) -> bool:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    return True\n\ndef probe(ctx: Context[int], OUGHTA_SLEEP: str = \"no\") -> Verdict:\n    ctx.write_store((ctx.read_store() or 0) + 10)\n    if OUGHTA_SLEEP == \"yes\":\n        ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe, timeout_in_ms = 60000)\n",
        sleep_cmd(30)
    );
    let dir = setup("every run", &rig);
    assert_eq!(run(dir.path(), &[]).0, 0);
    let state = state_files(dir.path());
    assert!(state.iter().all(Option::is_some), "{state:?}");
    (dir, state)
}

/// x's last.json, last.output, store.json and history.jsonl, where they exist.
fn state_files(p: &Path) -> Vec<Option<String>> {
    ["last.json", "last.output", "store.json", "history.jsonl"]
        .iter()
        .map(|f| std::fs::read_to_string(p.join(".oughta/rigs/x/state").join(f)).ok())
        .collect()
}

/// `oughta run` in `p`, with x's probe sleeping, as a child to interrupt.
fn sleeping_run(p: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(common::bin());
    cmd.arg("run")
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("OUGHTA_SLEEP", "yes");
    cmd
}

#[cfg(unix)]
#[test]
fn g08_interrupt_writes_nothing() {
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(800));
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[test]
fn example_cues_across_runs() {
    // The two example cues exactly as `oughta help contract` prints them, each completed with a
    // probe whose verdict the test picks.
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let section = text
        .split("### Example cues\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("an Example cues section");
    let examples: Vec<&str> = section
        .split("```python\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap())
        .collect();
    let example = |name: &str| {
        let cue = examples
            .iter()
            .find(|e| e.starts_with(&format!("# {name}:")))
            .unwrap_or_else(|| panic!("no {name} example in:\n{section}"));
        format!(
            "def probe(ctx: Context, OUGHTA_VERDICT: str) -> Verdict:\n    if OUGHTA_VERDICT == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"failing\")\n\n{cue}"
        )
    };
    // The result of one run with `env`: read or skipped.
    // A busy machine can push a cue's git calls over the 1-second cue limit (E0420; the wip ought
    // busy_machine_never_makes_a_cue_slow). That run is undone (its state files put back) and
    // tried again: what's checked here is what the cue decides, not how fast it is.
    let go = |p: &Path, env: &[(&str, &str)]| {
        let state = p.join(".oughta/rigs/x/state");
        for attempt in 1.. {
            let saved: Vec<(std::path::PathBuf, Vec<u8>)> = std::fs::read_dir(&state)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| (e.path(), std::fs::read(e.path()).unwrap()))
                .collect();
            let mut cmd = oughta(p);
            cmd.args(["run", "--format", "json"]);
            for (k, v) in env {
                cmd.env(k, v);
            }
            let out = cmd.output().unwrap();
            let j: Value = serde_json::from_slice(&out.stdout)
                .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
            let row = &j["oughts"][0];
            let slow_cue = row["reason"]
                .as_str()
                .is_some_and(|r| r.starts_with("E0420:"));
            if slow_cue && attempt < 5 {
                let _ = std::fs::remove_dir_all(&state);
                if !saved.is_empty() {
                    std::fs::create_dir_all(&state).unwrap();
                }
                for (path, bytes) in &saved {
                    std::fs::write(path, bytes).unwrap();
                }
                continue;
            }
            assert_ne!(row["verdict"], "ERROR", "{row}");
            return row["result"].as_str().unwrap().to_string();
        }
        unreachable!()
    };

    // backups_fresh: before 06:00 it skips; then it looks once a day, and keeps looking while the
    // last reading didn't pass. A time zone picks the local hour.
    let tz_for_hour = |hour: i8| {
        let mut now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC);
        if now.minute() == 59 && now.second() >= 30 {
            // Not across the hour while the runs go on.
            std::thread::sleep(Duration::from_secs(35));
            now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC);
        }
        let offset = (hour - now.hour() + 36) % 24 - 12;
        // POSIX TZ offsets are west of UTC: UTC-9 is nine hours ahead.
        format!("UTC{:+}", -offset)
    };
    let dir = setup("once a day, in the morning", &example("backups_fresh"));
    let p = dir.path();
    let night = tz_for_hour(3);
    let morning = tz_for_hour(12);
    let run_at = |tz: &str, verdict: &str| go(p, &[("TZ", tz), ("OUGHTA_VERDICT", verdict)]);
    assert_eq!(run_at(&night, "fail"), "skipped", "before 06:00");
    assert_eq!(run_at(&morning, "fail"), "read", "never read");
    assert_eq!(run_at(&morning, "fail"), "read", "the last reading failed");
    assert_eq!(run_at(&morning, "pass"), "read", "the last reading failed");
    assert_eq!(run_at(&morning, "pass"), "skipped", "passed today");
    assert_eq!(run_at(&night, "pass"), "skipped", "before 06:00");
    // The last reading a day earlier: the date changed.
    let last = ".oughta/rigs/x/state/last.json";
    let mut j: Value = serde_json::from_str(&read(p, last)).unwrap();
    let read_at: jiff::Timestamp = j["read_at"].as_str().unwrap().parse().unwrap();
    j["read_at"] = Value::String((read_at - jiff::SignedDuration::from_hours(24)).to_string());
    write(p, last, &j.to_string());
    assert_eq!(run_at(&morning, "pass"), "read", "a new day");

    // only_a_to_b: looks when a commit (or an uncommitted edit) adds an import to src/a, and
    // keeps looking while the last reading didn't pass.
    let dir = setup(
        "every time an import statement is added",
        &example("only_a_to_b"),
    );
    let p = dir.path();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(p)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    let commit = |text: &str| {
        write(p, "src/a", text);
        git(&["add", "-A"]);
        git(&["commit", "-q", "--allow-empty", "-m", "change"]);
    };
    git(&["init", "-q"]);
    commit("first\n");
    let run_with = |verdict: &str| go(p, &[("OUGHTA_VERDICT", verdict)]);
    assert_eq!(run_with("pass"), "read", "never checked");
    assert_eq!(run_with("pass"), "skipped", "nothing changed");
    commit("first\nsecond\n");
    assert_eq!(run_with("pass"), "skipped", "no import added");
    commit("first\nsecond\nimport os\n");
    assert_eq!(run_with("fail"), "read", "an import added");
    assert_eq!(run_with("fail"), "read", "the last reading failed");
    assert_eq!(run_with("pass"), "read", "the last reading failed");
    assert_eq!(run_with("pass"), "skipped", "nothing changed");
    write(p, "src/a", "first\nsecond\nimport os\nfrom x import y\n");
    assert_eq!(run_with("pass"), "read", "an uncommitted import");
}

#[cfg(windows)]
#[test]
fn g08_interrupt_writes_nothing() {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::{
        AllocConsole, CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent,
    };
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ctrl-Break goes through a console: without one (as under a service), make one for the run
    // to share. With a console already there, this does nothing.
    unsafe { AllocConsole() };
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path())
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let sent = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } != 0;
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(
        sent,
        "couldn't send Ctrl-Break: {}",
        std::io::Error::last_os_error()
    );
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[cfg(unix)]
#[test]
fn g08_sigterm_writes_nothing() {
    // SIGTERM, as a CI runner or a supervisor sends it; Ctrl-C is checked by interrupt_message.
    let (dir, before) = interrupted_setup();
    let mut child = sleeping_run(dir.path()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130));
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}

#[test]
fn g08_interrupt_while_waiting_for_the_project_lock() {
    // A run waiting for the project lock (held here, as `oughta lock` holds it) is interrupted
    // like any other: it stops waiting, writes nothing and exits 130 with E0703.
    let (dir, before) = interrupted_setup();
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(dir.path().join(".oughta/run.lock"))
        .unwrap();
    held.lock().unwrap();
    let mut run = sleeping_run(dir.path());
    run.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        run.creation_flags(CREATE_NEW_PROCESS_GROUP);
        common::ensure_console();
    }
    let mut child = run.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(child.try_wait().unwrap().is_none(), "the run didn't wait");
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
        if unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) } == 0 {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "couldn't send Ctrl-Break: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    #[cfg(unix)]
    std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    // Still holding the lock: the run must stop waiting on its own.
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() && started.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    if child.try_wait().unwrap().is_none() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("the run kept waiting for the lock after the interrupt");
    }
    let out = child.wait_with_output().unwrap();
    drop(held);
    assert_eq!(
        out.status.code(),
        Some(130),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "E0703: interrupted; nothing from this run was written\n"
    );
    assert_eq!(
        state_files(dir.path()),
        before,
        "no reading or store change"
    );
}
