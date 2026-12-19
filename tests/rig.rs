//! The rig contract: layout and `main()`, execution, the Starlark dialect, `Context`,
//! environment variables, the store, loading, results and meta-oughts (sections 3.2.1, 4).

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;

/// A rig for `when: always` whose probe takes `params` after `ctx` and runs `body`.
fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "def probe(ctx: Context{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// `oughta run ARGS --format json` with `env`: exit code and the row of `x`.
fn run_x(p: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, Value) {
    let mut cmd = oughta(p);
    cmd.arg("run").args(args).args(["--format", "json"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let row = v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "x")
        .cloned()
        .unwrap_or(Value::Null);
    (out.status.code().unwrap_or(-1), row)
}

/// The verdict and reason of `x` after one run.
fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let (_, row) = run_x(p, &[], env);
    (
        row["verdict"].as_str().unwrap_or("").to_string(),
        row["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with `why` in the status output.
fn assert_broken(when: &str, rig: &str, why: &str) {
    let dir = unlocked(when, rig);
    let p = dir.path();
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{rig}\n{text}");
    assert!(text.contains(why), "expected `{why}` for:\n{rig}\n{text}");
}

const PASS_PROBE: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n";

// ---- 3.2.1 Rig layout and main() ----

#[test]
fn main_builds_the_rig() {
    assert_broken("always", PASS_PROBE, "no main()");
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> int:\n    return 1\n"),
        "must return a Rig",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main(n: int) -> Rig:\n    return Rig().probe(probe)\n"),
        "main()",
    );
    // A repeated method, with its location.
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).probe(probe)\n"),
        "called twice",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).probe(probe)\n"),
        "rig.star:5",
    );
    // A multi-line chain in parentheses is fine.
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return (\n        Rig()\n        .probe(probe)\n    )\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}

#[test]
fn probe_is_required_with_a_positive_timeout() {
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig()\n"),
        "no probe",
    );
    for timeout in ["0", "-5"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {timeout})\n"
            ),
            "positive",
        );
    }
    // A mistyped argument is caught by the static check, before anything runs.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = \"5\")\n"
        ),
        "BROKEN",
    );
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 5000)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}

#[test]
fn cue_required_unless_always() {
    let cue = "def cue(ctx: Context) -> bool:\n    return True\n";
    assert_broken(
        "always",
        &format!("{cue}{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"),
        "remove .cue",
    );
    assert_broken(
        "hourly",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"),
        "add .cue",
    );
    let dir = setup(
        "hourly",
        &format!("{cue}{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}

// ---- 4.1 Execution ----

#[test]
fn rig_files_with_any_line_endings_run() {
    let rig = format!(
        "load(\"lib/h.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    )
    .replace("return Verdict.Pass", "return Verdict.Fail(H)")
    .replace('\n', "\r\n");
    let dir = unlocked("always", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/h.star", "H = \"crlf\"\r\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "crlf".into()));
}

#[test]
fn rig_files_with_a_byte_order_mark_run() {
    // Windows tools such as PowerShell 5.1's Set-Content -Encoding utf8 start files with one.
    let rig = format!(
        "\u{feff}load(\"lib/h.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    )
    .replace("return Verdict.Pass", "return Verdict.Fail(H)");
    let dir = unlocked("always", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/h.star", "\u{feff}H = \"bom\"\r\n");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "bom".into()));
}

#[test]
fn commands_run_in_the_project_root_with_stdin_closed() {
    // `git config --file` reads a path relative to the working directory, and
    // `git hash-object --stdin` reads standard input to its end.
    let body = "    a = ctx.run_command([\"git\", \"config\", \"--file\", \"marker.cfg\", \"--get\", \"a.b\"])\n    b = ctx.run_command([\"git\", \"hash-object\", \"--stdin\"], timeout_in_ms = 10000)\n    return Verdict.Fail(\"%s %s\" % (a.value.standard_output.strip(), b.value.standard_output.strip()))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    write(p, "marker.cfg", "[a]\n\tb = here\n");
    let empty_blob = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    assert_eq!(
        verdict(p, &[]),
        ("FAIL".into(), format!("here {empty_blob}"))
    );
    // Started from a subfolder, oughta still runs commands in the project root.
    write(p, "sub/marker.cfg", "[a]\n\tb = in-sub\n");
    let (_, row) = run_x(&p.join("sub"), &[], &[]);
    assert_eq!(row["reason"], format!("here {empty_blob}"), "{row}");
}

#[test]
fn commands_are_found_through_path() {
    let bin = tempfile::tempdir().unwrap();
    if cfg!(windows) {
        // Found through PATHEXT, as `npm` finds `npm.cmd`.
        write(bin.path(), "oughta-hello.cmd", "@echo hello from cmd\r\n");
    } else {
        let f = write(
            bin.path(),
            "oughta-hello",
            "#!/bin/sh\necho hello from cmd\n",
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let _ = f;
    }
    let body = "    r = ctx.run_command([\"oughta-hello\"])\n    if not r.is_ok:\n        return Verdict.Fail(r.error.kind)\n    return Verdict.Fail(r.value.standard_output.strip())";
    let dir = setup("always", &probe_rig("", body));
    let path = std::env::join_paths(
        std::iter::once(bin.path().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let path = path.to_str().unwrap();
    assert_eq!(
        verdict(dir.path(), &[("PATH", path)]),
        ("FAIL".into(), "hello from cmd".into())
    );
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "NotFound".into()));
}

#[test]
fn print_output_is_kept_and_shown_on_failure() {
    let body = "    print(\"printed-by-the-rig\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    if OUGHTA_V == \"error\":\n        fail(\"broke\")\n    return Verdict.Fail(\"bad\")";
    let dir = setup("always", &probe_rig(", OUGHTA_V: str", body));
    let p = dir.path();
    let human = |args: &[&str], v: &str| {
        let out = oughta(p)
            .arg("run")
            .args(args)
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(!human(&[], "pass").contains("printed-by-the-rig"));
    assert!(read(p, ".oughta/rigs/x/state/last.output").contains("printed-by-the-rig"));
    assert!(human(&["-v"], "pass").contains("printed-by-the-rig"));
    assert!(human(&[], "fail").contains("printed-by-the-rig"));
    let on_error = human(&[], "error");
    assert!(
        on_error.contains("ERROR") && on_error.contains("printed-by-the-rig"),
        "{on_error}"
    );
}

#[test]
fn run_command_has_its_own_timeout() {
    let sleep = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    };
    let body = format!(
        "    r = ctx.run_command({sleep}, timeout_in_ms = 500)\n    return Verdict.Fail(\"%s %s\" % (r.is_ok, r.error.kind))"
    );
    let dir = setup("always", &probe_rig("", &body));
    let start = Instant::now();
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "False TimedOut".into())
    );
    assert!(start.elapsed() < Duration::from_secs(20));
}

#[test]
fn run_command_timeout_stops_the_whole_tree() {
    // The command starts a background process that writes late.txt after 2 seconds, then
    // outlives the 1-second timeout; the probe looks for late.txt 4 seconds later.
    let (parent, wait) = if cfg!(windows) {
        (
            "[\"./parent.cmd\"]",
            "[\"ping\", \"-n\", \"5\", \"127.0.0.1\"]",
        )
    } else {
        (
            "[\"sh\", \"-c\", \"(sleep 2; echo late > late.txt) & sleep 30\"]",
            "[\"sleep\", \"4\"]",
        )
    };
    let body = format!(
        "    r = ctx.run_command({parent}, timeout_in_ms = 1000)\n    ctx.run_command({wait})\n    late = ctx.read_file(\"late.txt\")\n    return Verdict.Fail(\"%s %s\" % (r.error.kind, late.is_ok))"
    );
    let dir = setup("always", &probe_rig("", &body));
    let p = dir.path();
    write(
        p,
        "grand.cmd",
        "@ping -n 3 127.0.0.1 >nul\r\n@echo late> late.txt\r\n",
    );
    write(
        p,
        "parent.cmd",
        "@start /b cmd /c grand.cmd\r\n@ping -n 30 127.0.0.1 >nul\r\n",
    );
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "TimedOut False".into()));
}

// ---- 4.2 Rig language ----

#[test]
fn types_are_required() {
    let missing_param = "def judge(n) -> Verdict:\n    return Verdict.Pass\n\ndef probe(ctx: Context) -> Verdict:\n    return judge(1)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken("always", missing_param, "rig.star:1");
    assert_broken("always", missing_param, "no type annotation");
    let missing_return = "def judge(n: int):\n    return Verdict.Pass\n\ndef probe(ctx: Context) -> Verdict:\n    return judge(1)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken("always", missing_return, "no return type");
    // A type error the static checker sees, though the line never runs.
    let type_error = "def judge(n: int) -> Verdict:\n    return Verdict.Pass\n\ndef probe(ctx: Context) -> Verdict:\n    if False:\n        return judge(\"one\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken("always", type_error, "rig.star:6");
    // Every command that computes drift sees it.
    let dir = unlocked("always", type_error);
    let p = dir.path();
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("BROKEN"), "{out}");
    for cmd in ["run", "drill"] {
        let out = oughta(p).arg(cmd).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{cmd}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("BROKEN"),
            "{cmd}"
        );
    }
}

#[test]
fn standard_starlark_dialect() {
    let wrap = |body: &str| probe_rig("", body);
    assert_broken(
        "always",
        &wrap("    n = 0\n    while n < 3:\n        n += 1\n    return Verdict.Pass"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &wrap("    n = 1\n    return Verdict.Fail(f\"{n}\")"),
        "rig.star:3: f-strings aren't available in rigs; use `%` or `.format()`",
    );
    assert_broken(
        "always",
        &wrap("    try:\n        n = 1\n    except:\n        n = 2\n    return Verdict.Pass"),
        "BROKEN",
    );
    // Recursion is stopped when it happens.
    let recursive = "def down(n: int) -> int:\n    if n == 0:\n        return 0\n    return down(n - 1)\n\ndef probe(ctx: Context) -> Verdict:\n    down(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", recursive);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("`down` calls itself"), "{reason}");
    // `oughta help rig` tells agents, who write Python by habit.
    let out = oughta(dir.path()).args(["help", "rig"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    for rule in [
        "No `while`",
        "no recursion",
        "no `try`/`except`",
        "no f-strings",
    ] {
        assert!(text.contains(rule), "help rig lacks {rule}");
    }
}

#[test]
fn json_module_is_available() {
    let body = "    d = json.decode(\"{\\\"a\\\": [1, 2]}\")\n    return Verdict.Fail(json.encode(d[\"a\"]))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "[1,2]".into()));
}

#[test]
fn starlark_crate_is_pinned() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("starlark ="))
        .expect("starlark is a dependency");
    let version = line.split('"').nth(1).unwrap_or("");
    assert!(
        version.starts_with('=') && version[1..].split('.').count() == 3,
        "starlark must be pinned to one exact version: {line}"
    );
}

// ---- 4.2 Context ----

#[test]
fn context_has_exactly_its_members() {
    let body =
        "    return Verdict.Fail(\"%s %s\" % (ctx.ought_name, \",\".join(sorted(dir(ctx)))))";
    let dir = setup("always", &probe_rig("", body));
    let (_, reason) = verdict(dir.path(), &[]);
    assert_eq!(
        reason,
        "x create_ctx_for_rig,current_time,ought_name,previous_reading,read_file,read_store,run_command,run_command_as_verdict,write_store"
    );
}

#[test]
fn current_time_is_local_time() {
    let body = "    t = ctx.current_time\n    return Verdict.Fail(\"%s %d %d %d\" % (t.date_iso, t.hour_of_day, t.day_of_week, t.unix_time_in_ms))";
    let dir = setup("always", &probe_rig("", body));
    let before = jiff::Timestamp::now();
    let (_, reason) = verdict(dir.path(), &[]);
    let after = jiff::Timestamp::now();
    let parts: Vec<&str> = reason.split(' ').collect();
    let ms: i64 = parts[3].parse().unwrap();
    assert!(
        before.as_millisecond() <= ms && ms <= after.as_millisecond(),
        "{reason}"
    );
    let at = jiff::Timestamp::from_millisecond(ms)
        .unwrap()
        .to_zoned_datetime(jiff::tz::TimeZone::system());
    assert_eq!(parts[0], at.date().to_string());
    assert_eq!(parts[1], at.hour().to_string());
    // 1 = Monday … 7 = Sunday.
    assert_eq!(parts[2], at.weekday().to_monday_one_offset().to_string());

    // The run's start, not the moment it's read: the cue's value and the probe's, read after a
    // command and a sleep, are the same, and come before the sleep.
    let sleep = common::sleep_cmd(1);
    let rig = format!(
        "def cue(ctx: Context[int]) -> bool:\n    ctx.write_store(ctx.current_time.unix_time_in_ms)\n    ctx.run_command([\"git\", \"--version\"])\n    return True\n\n\
def probe(ctx: Context[int]) -> Verdict:\n    ctx.run_command({sleep})\n    return Verdict.Fail(\"%d %d\" % (ctx.read_store(), ctx.current_time.unix_time_in_ms))\n\n\
def main() -> Rig:\n    return Rig().cue(cue).probe(probe, timeout_in_ms = 30000)\n"
    );
    let dir = setup("hourly", &rig);
    let before = jiff::Timestamp::now();
    let (_, reason) = verdict(dir.path(), &[]);
    let after = jiff::Timestamp::now();
    let ms: Vec<i64> = reason.split(' ').map(|n| n.parse().unwrap()).collect();
    assert_eq!(ms[0], ms[1], "{reason}");
    assert!(
        before.as_millisecond() <= ms[1] && ms[1] + 1000 <= after.as_millisecond(),
        "{before} {reason} {after}"
    );
}

#[test]
fn previous_reading_is_from_the_current_hashes() {
    let body = "    last = ctx.previous_reading\n    if last == None:\n        print(\"previous: none\")\n    else:\n        print(\"previous: %s passed_at=%s read_at=%s\" % (last.verdict_kind, last.last_passed_at != None, last.read_at.date_iso != \"\"))\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"bad\")";
    let dir = setup("always", &probe_rig(", OUGHTA_V: str", body));
    let p = dir.path();
    let go = |v: &str| {
        run_x(p, &[], &[("OUGHTA_V", v)]);
        read(p, ".oughta/rigs/x/state/last.output")
            .trim()
            .to_string()
    };
    assert_eq!(go("fail"), "previous: none");
    assert_eq!(
        go("pass"),
        "previous: Verdict.Fail passed_at=False read_at=True"
    );
    assert_eq!(
        go("fail"),
        "previous: Verdict.Pass passed_at=True read_at=True"
    );
    // A new intent: the last reading no longer counts.
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X, reworded.\n  when: always\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(go("fail"), "previous: none");
}

#[test]
fn command_errors_are_values() {
    let body = "    a = ctx.run_command([\"git\", \"no-such-subcommand\"])\n    b = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\"%s %s %s | %s %s %s\" % (a.is_ok, a.value.exit_code != 0, a.value.standard_error != \"\", b.is_ok, b.error.kind, \"no-such-command-oughta\" in b.error.message))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True True True | False NotFound True".into())
    );
    // Reading the wrong side of a Result is a bug: ERROR.
    for body in [
        "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(r.value.standard_output)",
        "    r = ctx.run_command([\"git\", \"--version\"])\n    return Verdict.Fail(r.error.message)",
    ] {
        let dir = setup("always", &probe_rig("", body));
        let (v, reason) = verdict(dir.path(), &[]);
        assert_eq!(v, "ERROR", "{body}");
        // It never suggests the very attribute that was read.
        let read = if body.contains(".value") {
            "value"
        } else {
            "error"
        };
        assert!(
            reason.contains(&format!("has no attribute `{read}`"))
                && !reason.contains(&format!("did you mean `{read}`")),
            "{reason}"
        );
    }
}

#[test]
fn run_command_as_verdict_maps_results() {
    let body = "    a = ctx.run_command_as_verdict([\"git\", \"--version\"])\n    b = ctx.run_command_as_verdict([\"git\", \"no-such-subcommand\"])\n    c = ctx.run_command_as_verdict([\"no-such-command-oughta\"])\n    print(b.reason)\n    print(c.reason)\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Fail, c.kind == Verdict.Unknown))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "True True True".into()));
    let printed = read(p, ".oughta/rigs/x/state/last.output");
    assert!(printed.contains("exit code 1"), "{printed}");
    assert!(printed.contains("no-such-subcommand"), "{printed}");
    assert!(printed.contains("no-such-command-oughta"), "{printed}");
}

#[test]
fn read_file_returns_results() {
    let body = "    out = []\n    for path in [\"data/a.txt\", \"data/missing.txt\", \"data\", \"data/binary.bin\"]:\n        r = ctx.read_file(path)\n        out.append(r.value.strip() if r.is_ok else r.error.kind)\n    return Verdict.Fail(\" \".join(out))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    write(p, "data/a.txt", "text\n");
    std::fs::write(p.join("data/binary.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            "text NotFound CouldNotStart CouldNotStart".into()
        )
    );
    // A path leaving the project root is a bug: ERROR.
    let outside = if cfg!(windows) {
        "C:/x.txt"
    } else {
        "/etc/hosts"
    };
    for path in ["../x.txt", outside] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    r = ctx.read_file(\"{path}\")\n    return Verdict.Pass"),
            ),
        );
        assert_eq!(verdict(dir.path(), &[]).0, "ERROR", "{path}");
    }
}

// ---- 4.2 Environment variables ----

#[test]
fn parameter_names_decide_what_is_passed() {
    assert_broken(
        "always",
        &probe_rig(", OUGHTA_N: int", "    return Verdict.Pass"),
        "must be typed str",
    );
    assert_broken(
        "always",
        &probe_rig(", value: str", "    return Verdict.Pass"),
        "`value`",
    );
    assert_broken(
        "always",
        &probe_rig(", param: int", "    return Verdict.Pass"),
        "`param`",
    );
    assert_broken(
        "hourly",
        &format!(
            "def cue(ctx: Context, param: int) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        ),
        "`param`",
    );
    // Order doesn't matter; optional ones have a default.
    let rig = "def probe(OUGHTA_A: str, ctx: Context, OUGHTA_B: str = \"b\") -> Verdict:\n    return Verdict.Fail(\"%s %s %s\" % (OUGHTA_A, OUGHTA_B, ctx.ought_name))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[("OUGHTA_A", "a")]),
        ("FAIL".into(), "a b x".into())
    );
}

#[test]
fn environment_names_match_case_insensitively_on_windows() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_MIXED: str",
            "    return Verdict.Fail(OUGHTA_MIXED)",
        ),
    );
    let (v, reason) = verdict(dir.path(), &[("Oughta_Mixed", "m")]);
    if cfg!(windows) {
        assert_eq!((v.as_str(), reason.as_str()), ("FAIL", "m"));
    } else {
        assert_eq!(v, "ERROR");
        assert!(reason.contains("OUGHTA_MIXED"), "{reason}");
    }
}

// ---- 4.2 Store ----

#[test]
fn store_is_typed_by_context() {
    let uses = |ctx: &str, line: &str| {
        format!(
            "Store = record(a = str, n = int)\n\ndef probe(ctx: {ctx}) -> Verdict:\n    {line}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    // No store type, no store methods; a wrong value or field is rejected before running.
    assert_broken("always", &uses("Context", "ctx.read_store()"), "read_store");
    assert_broken(
        "always",
        &uses("Context[str]", "ctx.write_store(1)"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &uses(
            "Context[Store]",
            "s = ctx.read_store()\n    if s != None:\n        print(s.missing)",
        ),
        "missing",
    );
    // All store users of one rig agree on the type.
    assert_broken(
        "hourly",
        "def cue(ctx: Context[int]) -> bool:\n    return True\n\ndef probe(ctx: Context[str]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
        "different store types",
    );
    // A record and a nested JSON type round-trip whole between readings.
    for (ty, first, value) in [
        ("Store", "Store(a = \"x\", n = 1)", "a=\"x\", n=1"),
        ("dict[str, list[int]]", "{\"k\": [1, 2]}", "{\"k\": [1, 2]}"),
        ("bool", "True", "True"),
    ] {
        let rig = format!(
            "Store = record(a = str, n = int)\n\ndef probe(ctx: Context[{ty}]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store({first})\n    return Verdict.Fail(\"got %s\" % repr(s))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        );
        let dir = setup("always", &rig);
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{ty}");
        let (_, reason) = verdict(p, &[]);
        assert!(reason.contains(value), "{ty}: {reason}");
    }
}

#[test]
fn store_round_trips_nested_records() {
    // Records inside a record, a list and a dict, next to a dict with a record's field names.
    let types = "Inner = record(n = int)\nOuter = record(inner = Inner, items = list[Inner], by = dict[str, Inner], plain = dict[str, int])\n\n";
    for (ty, first, value) in [
        (
            "Outer",
            "Outer(inner = Inner(n = 1), items = [Inner(n = 2)], by = {\"k\": Inner(n = 3)}, plain = {\"n\": 4})",
            "record[Outer](inner=record[Inner](n=1), items=[record[Inner](n=2)], by={\"k\": record[Inner](n=3)}, plain={\"n\": 4})",
        ),
        ("list[Inner]", "[Inner(n = 5)]", "[record[Inner](n=5)]"),
        ("dict[str, int]", "{\"n\": 6}", "{\"n\": 6}"),
    ] {
        let rig = format!(
            "{types}def probe(ctx: Context[{ty}]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store({first})\n    return Verdict.Fail(\"got %s\" % repr(s))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        );
        let dir = setup("always", &rig);
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{ty}");
        assert_eq!(verdict(p, &[]).1, format!("got {value}"), "{ty}");
    }

    // Record types with the same field names: JSON can't tell them apart, but the type of the
    // field holding them can, however many fields and records there are.
    let fields: Vec<String> = (0..12)
        .map(|n| format!("f{n} = {}", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    let values: Vec<String> = (0..12)
        .map(|n| format!("f{n} = {}(v = [])", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    let types = format!(
        "A = record(v = list[int])\nB = record(v = list[str])\nMany = record({})\nWrap = record(b = B)\n\n",
        fields.join(", ")
    );
    let rig = format!(
        "{types}def probe(ctx: Context[list[Many | Wrap]]) -> Verdict:\n    s = ctx.read_store()\n    if s == None:\n        ctx.write_store([Many({})] * 20)\n    elif len(s) == 20:\n        ctx.write_store([Wrap(b = B(v = []))] * 11000)\n    return Verdict.Fail(\"got %s\" % repr(s and (len(s), s[0])))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        values.join(", ")
    );
    let dir = setup("always", &rig);
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "got None".into()));
    let many: Vec<String> = (0..12)
        .map(|n| format!("f{n}=record[{}](v=[])", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            format!("got (20, record[Many]({}))", many.join(", "))
        )
    );
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            "got (11000, record[Wrap](b=record[B](v=[])))".into()
        )
    );
}

#[test]
fn store_starts_fresh_when_it_no_longer_fits() {
    let body = "    n = ctx.read_store()\n    ctx.write_store((n or 0) + 1)\n    return Verdict.Fail(\"n=%s\" % n)";
    let dir = setup("always", &probe_rig("[int]", body));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    let store = read(p, ".oughta/rigs/x/state/store.json");
    assert!(store.contains("rig_hash"), "{store}");
    // A value that no longer matches the type reads as None.
    std::fs::write(
        p.join(".oughta/rigs/x/state/store.json"),
        store.replace("\"value\": 2", "\"value\": \"two\""),
    )
    .unwrap();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // An unreadable store reads as None.
    write(p, ".oughta/rigs/x/state/store.json", "{ broken");
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // A changed rig starts fresh.
    let rig = read(p, ".oughta/rigs/x/rig.star");
    write(p, ".oughta/rigs/x/rig.star", &format!("{rig}# changed\n"));
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    // So does a changed intent.
    let spec = read(p, "oughts/t.yaml");
    write(p, "oughts/t.yaml", &spec.replace("X.", "X, reworded."));
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
    // And a changed when, with the rig unchanged.
    let cue = "def cue(ctx: Context[int]) -> bool:\n    return True\n\n";
    let rig = probe_rig("[int]", body).replace("return Rig().probe", "return Rig().cue(cue).probe");
    let dir = setup("hourly", &format!("{cue}{rig}"));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "n=None");
    assert_eq!(verdict(p, &[]).1, "n=1");
    let spec = read(p, "oughts/t.yaml");
    write(
        p,
        "oughts/t.yaml",
        &spec.replace("when: hourly", "when: every two hours"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=None");
}

// ---- 4.2 Loading ----

#[test]
fn load_paths_start_from_folder_roots() {
    let rig = "load(\"lib/a.star\", \"A\")\nload(\"shared:util/s.star\", \"S\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(A + \" \" + S)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = unlocked("always", rig);
    let p = dir.path();
    // From lib/a.star, "lib/b.star" still starts at the rig folder's root.
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = \"a\" + B\n",
    );
    write(p, ".oughta/rigs/x/lib/b.star", "B = \"b\"\n");
    // In shared/, a plain relative load starts at .oughta/shared/.
    write(
        p,
        ".oughta/shared/util/s.star",
        "load(\"t.star\", \"T\")\nS = \"s\" + T\n",
    );
    write(p, ".oughta/shared/t.star", "T = \"t\"\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "ab st".into()));
    // `..` and absolute paths never leave the folder.
    for path in ["../y/h.star", "shared:../rigs/x/lib/b.star", "/tmp/h.star"] {
        let bad = format!(
            "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        );
        assert_broken("always", &bad, "without `..` or absolute paths");
    }
}

#[test]
fn loaded_rigs_run_only_their_top_level() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"rig:y\", \"helper\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(helper())\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    // y's relative load starts from y's folder; its main() is never called by x.
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "load(\"lib/c.star\", \"C\")\n\ndef helper() -> str:\n    return \"from y \" + C\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    print(\"main of y ran\")\n    return Rig().probe(probe)\n",
    );
    write(p, ".oughta/rigs/y/lib/c.star", "C = \"c\"\n");
    assert_eq!(lock(p, &[]).0, 0);
    let (_, row) = run_x(p, &["x"], &[]);
    assert_eq!(row["reason"], "from y c", "{row}");
    assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("main of y ran"));
}

// ---- 4.3 Results ----

#[test]
fn cue_answers_with_a_bool() {
    let rig = |ret: &str, value: &str| {
        format!(
            "def cue(ctx: Context) -> {ret}:\n    return {value}\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        )
    };
    let dir = setup("hourly", &rig("bool", "True"));
    assert_eq!(run_x(dir.path(), &[], &[]).1["result"], "read");
    let dir = setup("hourly", &rig("bool", "False"));
    let (_, row) = run_x(dir.path(), &[], &[]);
    assert_eq!(row["result"], "skipped", "{row}");
    assert_broken(
        "hourly",
        &rig("str", "\"yes\""),
        "must be declared `-> bool`",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context) -> bool:\n    return True\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "must be declared `-> Verdict`",
    );
}

#[test]
fn error_comes_only_from_failures() {
    // ERROR can't be returned or made.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Error(\"x\")"),
        "can't be called",
    );
    // A wrongly typed value the static check can't see is ERROR when it's returned.
    let dir = setup("always", &probe_rig("", "    return json.decode(\"1\")"));
    assert_eq!(verdict(dir.path(), &[]).0, "ERROR");
    // fail() is ERROR, with its message.
    let dir = setup("always", &probe_rig("", "    fail(\"boom\")"));
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("boom"), "{reason}");
}

#[test]
fn verdicts_compare_by_kind() {
    let body = "    f = Verdict.Fail(\"why\")\n    u = Verdict.Unknown(\"offline\")\n    p = Verdict.Pass\n    return Verdict.Fail(\"%s %s %s %s %r\" % (f.kind == Verdict.Fail, f.reason, u.kind == Verdict.Unknown, p.kind == Verdict.Pass, p.reason))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True why True True \"\"".into())
    );
    // Comparing a Verdict with a kind using == is a type error, never silently False.
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    f = Verdict.Fail(\"why\")
    if f == Verdict.Fail:
        return Verdict.Pass
    return Verdict.Fail(\"not equal\")",
        ),
        "rig.star:3",
    );
    // Pass takes no reason.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Pass(\"x\")"),
        "can't be called",
    );
}

// ---- 4.4 Meta-oughts ----

#[test]
fn created_context_reads_the_target_store_read_only() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context[int]) -> Verdict:\n    ctx.write_store(5)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!(
            "def probe(ctx: Context, OUGHTA_FOO: str) -> Verdict:\n    c = ctx.create_ctx_for_rig(\"x\")\n    before = c.read_store()\n    c.write_store(9)\n    out = c.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s %s\" % (c.ought_name, before, c.read_store(), \"OUGHTA_FOO\" in out))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
    );
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).args(["run", "x"]).assert().success();
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    // Its name, the target's store, writes discarded, nothing injected.
    assert_eq!(v["oughts"][0]["reason"], "x 5 5 False", "{v}");
    assert!(read(p, ".oughta/rigs/x/state/store.json").contains('5'));
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}

#[test]
fn created_context_is_typed_any() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context[int]) -> Verdict:\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    // A loaded probe typed Context[int] takes it, and its members aren't checked statically:
    // a misspelled one is a runtime ERROR, not BROKEN.
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: Context) -> Verdict:\n    c = ctx.create_ctx_for_rig(\"x\")\n    v = other(c)\n    if ctx.ought_name == \"never\":\n        return Verdict.Fail(c.no_such_member)\n    return Verdict.Fail(\"other gave %s\" % v.reason)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    write(p, ".oughta/rigs/meta/rig.star", meta);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["reason"], "other gave x fails", "{v}");
}

#[test]
fn read_only_commands_work_inside_rigs() {
    let body = "    a = ctx.run_command_as_verdict([OUGHTA_BIN, \"status\", \"--format\", \"json\"])\n    b = ctx.run_command_as_verdict([OUGHTA_BIN, \"history\", \"--format\", \"json\"])\n    c = ctx.run_command([OUGHTA_BIN, \"run\"])\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Pass, c.value.exit_code))";
    let dir = setup("always", &probe_rig(", OUGHTA_BIN: str", body));
    let bin = common::bin();
    let (_, reason) = verdict(dir.path(), &[("OUGHTA_BIN", bin.to_str().unwrap())]);
    assert_eq!(reason, "True True 2");
}

#[test]
fn nested_runs_of_other_projects_are_allowed() {
    let dir = setup("always", &probe_rig("", "    return Verdict.Pass"));
    let p = dir.path();
    let other = tempfile::tempdir().unwrap();
    for args in [
        &["run"][..],
        &["drill"],
        &["lock"],
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", other.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
    }
    // The same project, spelled differently, is refused.
    let spelled = if cfg!(windows) {
        p.to_string_lossy().to_uppercase()
    } else {
        format!("{}/.oughta/..", p.display())
    };
    for args in [
        &["run"][..],
        &["drill"],
        &["lock"],
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    ] {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_IS_RUNNING", &spelled)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?} {spelled}: {out:?}");
    }
}

#[test]
fn rigs_get_the_root_without_the_verbatim_prefix() {
    let print = if cfg!(windows) {
        r#"["cmd", "/C", "echo %OUGHTA_IS_RUNNING%"]"#
    } else {
        r#"["sh", "-c", "echo \"$OUGHTA_IS_RUNNING\""]"#
    };
    let body = format!(
        "    out = ctx.run_command({print}).value.standard_output\n    return Verdict.Fail(out.strip())"
    );
    let dir = setup("always", &probe_rig("", &body));
    let (_, reason) = verdict(dir.path(), &[]);
    // The canonical root; on Windows, canonicalize gives the verbatim form \\?\C:\....
    let canonical = std::fs::canonicalize(dir.path()).unwrap();
    let canonical = canonical.to_str().unwrap();
    let expected = canonical.strip_prefix(r"\\?\").unwrap_or(canonical);
    assert!(!reason.starts_with(r"\\?\"), "{reason}");
    assert_eq!(reason, expected);
}

// ---- 4.5 Hashing boundary ----

#[test]
fn contract_states_the_hashing_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let boundary = "`oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. If your rig depends on anything outside them (packages, toolchains, system tools), pin it in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin. Unpinned dependencies are not protected: changes to them will not show as drift.";
    assert!(text.contains(boundary), "{text}");
}
