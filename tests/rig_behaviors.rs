//! The rig contract in detail: rig function shapes, the builder, loading, Context members,
//! verdict values, drill cases and the rig examples in the docs. One test per `rig_*` ought
//! under `oughts/tool/rigs/`.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;

/// A project with the concrete oughts `x` and `meta` (both `when: always`), not locked.
fn pair(x: &str, meta: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", x);
    write(p, ".oughta/rigs/meta/rig.star", meta);
    dir
}

/// A rig for `when: always` whose probe takes `params` after `ctx` and runs `body`.
fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: Context{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// Hides a value's type from the static typechecker, so the check happens at runtime.
const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

const PASS_PROBE: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n";

/// `oughta run ARGS --format json` with `env`: exit code and the row of `name`.
fn run_row(p: &Path, name: &str, args: &[&str], env: &[(&str, &str)]) -> (i32, Value) {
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
        .find(|r| r["name"] == name)
        .cloned()
        .unwrap_or(Value::Null);
    (out.status.code().unwrap_or(-1), row)
}

/// The verdict and reason of `x` after one run.
fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let (_, row) = run_row(p, "x", &[], env);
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

/// Asserts that a locked rig's reading is ERROR with `why` in its reason.
fn assert_error(rig: &str, why: &str) {
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR", "{rig}\n{reason}");
    assert!(
        reason.contains(why),
        "expected `{why}` for:\n{rig}\n{reason}"
    );
}

/// A command that sleeps for 30 seconds, as a Starlark list.
fn sleep_30() -> &'static str {
    if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    }
}

fn drill(p: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(p).arg("drill").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

/// A rig whose real probe and drill probe share `judge`; `case_body` is the drill probe's body.
fn drill_rig(case_body: &str, cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: Context) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: Context, param: int) -> Verdict:\n{case_body}\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

// ---- rig functions ----

#[test]
fn rig_functions_defined_with_def() {
    assert_broken(
        "always",
        "def main() -> Rig:\n    return Rig().probe(\"probe\")\n",
        "is not a function defined with def",
    );
    // Not a def, as a cue and as a drill probe.
    let cases = "cases = [(1, Verdict.Pass), (2, Verdict.Fail)]";
    for (when, main) in [
        ("hourly", "Rig().cue(\"cue\").probe(probe)".to_string()),
        (
            "always",
            format!("Rig().probe(probe).drill_probe(\"case\", {cases})"),
        ),
    ] {
        assert_broken(
            when,
            &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return {main}\n"),
            "is not a function defined with def",
        );
    }
    // *args or **kwargs, on a probe, a cue and a drill probe.
    for rest in ["*rest: str", "**rest: str"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: Context, {rest}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "can't take *args or **kwargs",
        );
        assert_broken(
            "hourly",
            &format!(
                "def cue(ctx: Context, {rest}) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
            ),
            "can't take *args or **kwargs",
        );
        assert_broken(
            "always",
            &format!(
                "def case(ctx: Context, param: int, {rest}) -> Verdict:\n    return Verdict.Pass\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, {cases})\n"
            ),
            "can't take *args or **kwargs",
        );
    }
    // A function defined with def in a loaded file is fine.
    let dir = unlocked(
        "always",
        "load(\"lib/p.star\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(dir.path(), ".oughta/rigs/x/lib/p.star", PASS_PROBE);
    assert_eq!(lock(dir.path(), &["x"]).0, 0);
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}

#[test]
fn rig_ctx_typed_context() {
    for ty in ["str", "int"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: {ty}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "must be typed Context or Context[T]",
        );
    }
}

#[test]
fn rig_env_parameter_names() {
    let dir = setup(
        "always",
        &probe_rig(", OUGHTA_V2: str", "    return Verdict.Fail(OUGHTA_V2)"),
    );
    assert_eq!(
        verdict(dir.path(), &[("OUGHTA_V2", "v")]),
        ("FAIL".into(), "v".into())
    );
    for name in ["Oughta_v", "_OUGHTA", "oughta"] {
        assert_broken(
            "always",
            &probe_rig(&format!(", {name}: str"), "    return Verdict.Pass"),
            &format!("parameter `{name}`"),
        );
    }
}

#[test]
fn rig_drill_probe_returns_verdict() {
    let rig = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> bool:\n    return param < 10\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (20, Verdict.Fail)])\n";
    assert_broken("always", rig, "must be declared `-> Verdict`");
}

#[test]
fn rig_annotation_errors_suggest_a_fix() {
    let main = "\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken(
        "always",
        &format!("def probe(ctx) -> Verdict:\n    return Verdict.Pass\n{main}"),
        "as in `ctx: Context`",
    );
    assert_broken(
        "always",
        &format!("def probe(ctx: Context, OUGHTA_X) -> Verdict:\n    return Verdict.Pass\n{main}"),
        "as in `OUGHTA_X: str`",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "as in `param: int`",
    );
    assert_broken(
        "always",
        &format!("def judge(n: int):\n    return Verdict.Pass\n\n{PASS_PROBE}{main}"),
        "as in `def judge(...) -> Verdict:`",
    );
}

#[test]
fn rig_errors_located_by_file_and_line() {
    // In rig.star: the repeated method is on line 5.
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).probe(probe)\n"),
        ".oughta/rigs/x/rig.star:5: ",
    );
    // In a loaded file: its path from the project root, with forward slashes on every platform.
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/h.star\", \"h\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
    );
    write(
        dir.path(),
        ".oughta/rigs/x/lib/h.star",
        "def h() -> int:\n    return \"text\"\n",
    );
    let text = status_text(dir.path());
    assert!(text.contains(".oughta/rigs/x/lib/h.star:2: "), "{text}");
    // An error raised while main() runs starts with `main(): `.
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    fail(\"no rig today\")\n"),
        "main(): ",
    );
}

#[test]
fn rig_lambdas_and_top_level_statements() {
    let main = "\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nF = lambda n: n\n{main}"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nif True:\n    N = 1\n{main}"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\nfor n in [1]:\n    N = n\n{main}"),
        "BROKEN",
    );
    // Keyword-only parameters are allowed.
    let rig = format!(
        "def judge(n: int, *, limit: int = 10) -> Verdict:\n    if n > limit:\n        return Verdict.Fail(\"%d over %d\" % (n, limit))\n    return Verdict.Pass\n\ndef probe(ctx: Context) -> Verdict:\n    return judge(12, limit = 11)\n{main}"
    );
    let dir = setup("always", &rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "12 over 11".into())
    );
}

#[test]
fn rig_recursion_error_names_function() {
    // Calling itself directly.
    let rig = "def down(n: int) -> int:\n    if n == 0:\n        return 0\n    return down(n - 1)\n\ndef probe(ctx: Context) -> Verdict:\n    down(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "`down` calls itself; Starlark has no recursion, so use a `for` loop over a finite range"
        ),
        "{reason}"
    );
    // Calling itself through another function is recursion too.
    let rig = "def a(n: int) -> int:\n    if n == 0:\n        return 0\n    return b(n)\n\ndef b(n: int) -> int:\n    return a(n - 1)\n\ndef probe(ctx: Context) -> Verdict:\n    a(3)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "`a` calls itself; Starlark has no recursion, so use a `for` loop over a finite range"
        ),
        "{reason}"
    );
    // Functions of the same name in different files are different functions.
    let dir = unlocked(
        "always",
        "load(\"lib/h.star\", lib_helper = \"helper\")\n\ndef helper() -> str:\n    return lib_helper()\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(helper())\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/h.star",
        "def helper() -> str:\n    return \"from lib\"\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "from lib".into()));
}

#[test]
fn nested_functions_of_the_same_name_are_not_recursion() {
    // Two different nested `h`, one calling the other through `b`.
    let rig = "def a() -> int:\n    def h() -> int:\n        return b()\n    return h()\n\ndef b() -> int:\n    def h() -> int:\n        return 1\n    return h()\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"got %d\" % a())\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "got 1".into()));
    // The same nested function on the stack twice is still recursion.
    let rig = "def a(n: int) -> int:\n    def h(m: int) -> int:\n        if m == 0:\n            return 0\n        return a(m - 1)\n    return h(n)\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"got %d\" % a(2))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(reason.contains("calls itself"), "{reason}");
}

#[test]
fn rig_missing_env_reason() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_NOPE: str",
            "    print(\"the probe ran\")\n    return Verdict.Pass",
        ),
    );
    let p = dir.path();
    assert_eq!(
        verdict(p, &[]),
        (
            "ERROR".into(),
            "environment variable OUGHTA_NOPE is not set".into()
        )
    );
    assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("the probe ran"));
}

#[test]
fn rig_env_not_unicode_reason() {
    #[cfg(unix)]
    let bad = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![b'a', 0xff])
    };
    #[cfg(windows)]
    let bad = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[u16::from(b'a'), 0xd800])
    };
    // Required or not, the function isn't called with a value it can't hold.
    for params in [", OUGHTA_BAD: str", ", OUGHTA_BAD: str = \"default\""] {
        let dir = setup(
            "always",
            &probe_rig(
                params,
                "    print(\"the probe ran\")\n    return Verdict.Pass",
            ),
        );
        let p = dir.path();
        let out = oughta(p)
            .args(["run", "x", "--format", "json"])
            .env("OUGHTA_BAD", &bad)
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let r = &v["oughts"][0];
        assert_eq!(r["verdict"], "ERROR", "{params}: {r}");
        assert_eq!(
            r["reason"], "environment variable OUGHTA_BAD is not valid Unicode",
            "{params}"
        );
        assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("the probe ran"));
    }
}

#[test]
fn rig_api_types_in_annotations() {
    let rig = "def describe(t: Time, last: PreviousReading | None, r: Result, o: CommandOutput, e: CommandError, k: VerdictKind) -> str:\n    return \"%s %s %s %d %s %s\" % (t.date_iso != \"\", last == None, r.is_ok, o.exit_code, e.kind, k == Verdict.Pass)\n\n\
def probe(ctx: Context) -> Verdict:\n    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(describe(ctx.current_time, ctx.previous_reading, ok, ok.value, missing.error, Verdict.Pass))\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True True True 0 NotFound True".into())
    );
}

// ---- the builder ----

#[test]
fn rig_builder_call_shapes() {
    let case = "def case(ctx: Context, param: int) -> Verdict:\n    return Verdict.Pass\n";
    let cue = "def cue(ctx: Context) -> bool:\n    return True\n";
    for (when, main) in [
        ("always", "Rig(1).probe(probe)"),
        ("always", "Rig(x = 1).probe(probe)"),
        ("always", "Rig().probe(probe, 5000)"),
        ("always", "Rig().probe(function = probe)"),
        ("hourly", "Rig().cue(function = cue).probe(probe)"),
        ("hourly", "Rig().cue(cue, 1).probe(probe)"),
        (
            "always",
            "Rig().probe(probe).drill_probe(case, [(1, Verdict.Pass), (2, Verdict.Fail)])",
        ),
        (
            "always",
            "Rig().probe(probe).drill_probe(function = case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])",
        ),
    ] {
        assert_broken(
            when,
            &format!("{PASS_PROBE}\n{case}\n{cue}\ndef main() -> Rig:\n    return {main}\n"),
            "BROKEN",
        );
    }
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 2000)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}

#[test]
fn rig_timeouts_at_most_i32_max() {
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 2147483647)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // A larger one, even beyond 64 bits, says so in plain words.
    let limit = "timeout_in_ms must be a positive integer, at most 2147483647";
    for ms in ["2147483648", "100000000000000000000000"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {ms})\n"
            ),
            &format!("main(): .oughta/rigs/x/rig.star:5: {limit}"),
        );
    }
    let body = |ms: &str| {
        format!(
            "    r = ctx.run_command([\"git\", \"--version\"], timeout_in_ms = {ms})\n    return Verdict.Fail(\"ran %s\" % r.is_ok)"
        )
    };
    let dir = setup("always", &probe_rig("", &body("2147483647")));
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "ran True".into()));
    for ms in ["2147483648", "100000000000000000000000"] {
        assert_error(
            &probe_rig("", &body(ms)),
            "ctx.run_command: timeout_in_ms must be a positive integer, at most 2147483647",
        );
    }
}

#[test]
fn rig_load_stopped_after_five_seconds() {
    let slow = "def slow() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\n";
    // Stopped in the top level, and in main().
    for rig in [
        format!(
            "{slow}N = slow()\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
        format!(
            "{slow}{PASS_PROBE}\ndef main() -> Rig:\n    slow()\n    return Rig().probe(probe)\n"
        ),
    ] {
        let dir = unlocked("always", &rig);
        let start = Instant::now();
        let text = status_text(dir.path());
        let took = start.elapsed();
        assert!(
            text.contains("BROKEN") && text.contains("timeout"),
            "{text}"
        );
        assert!(
            took >= Duration::from_millis(4900) && took < Duration::from_secs(30),
            "{took:?}"
        );
    }
}

#[test]
fn rig_load_has_five_seconds() {
    let slow = "def spin() -> int:
    n = 0
    for i in range(1000000000):
        n += i
    return n

";
    // A slow top level and a slow main(), checking drift and in a reading: each stopped at 5 s.
    for rig in [
        format!(
            "{slow}N = spin()

{PASS_PROBE}
def main() -> Rig:
    return Rig().probe(probe)
"
        ),
        format!(
            "{slow}{PASS_PROBE}
def main() -> Rig:
    spin()
    return Rig().probe(probe)
"
        ),
    ] {
        let dir = unlocked("always", &rig);
        let p = dir.path();
        let start = Instant::now();
        let text = status_text(p);
        let checking = start.elapsed();
        assert!(
            text.contains("BROKEN") && text.contains("timeout"),
            "{text}"
        );
        let start = Instant::now();
        let (code, row) = run_row(p, "x", &["--skip-cue", "--drift", "MISSING"], &[]);
        let reading = start.elapsed();
        assert_eq!(code, 1, "{row}");
        assert_eq!(row["drift"], "BROKEN", "{row}");
        assert!(row.to_string().contains("timeout"), "{row}");
        for took in [checking, reading] {
            assert!(
                took >= Duration::from_millis(4900) && took < Duration::from_secs(30),
                "{took:?}"
            );
        }
    }
}

// ---- loading ----

#[test]
fn rig_load_paths_forward_slashes() {
    for path in ["lib\\\\h.star", "shared:"] {
        let dir = unlocked(
            "always",
            &format!(
                "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
        );
        let p = dir.path();
        write(p, ".oughta/rigs/x/lib/h.star", "H = 1\n");
        let text = status_text(p);
        assert_eq!(drift_of(p, "x"), "BROKEN", "{path}: {text}");
        assert!(
            text.contains(
                "paths are relative to the rig folder (or shared:), without `..` or absolute paths"
            ),
            "{path}: {text}"
        );
    }
}

#[test]
fn rig_missing_load_is_broken() {
    assert_broken(
        "always",
        &format!(
            "load(\"lib/none.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
        ".oughta/rigs/x/lib/none.star doesn't exist",
    );
    // A concrete ought whose rig isn't written yet.
    let dir = pair(
        "load(\"rig:meta\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        PASS_PROBE,
    );
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/meta")).unwrap();
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(".oughta/rigs/meta/rig.star doesn't exist"),
        "{text}"
    );
}

#[test]
fn rig_load_path_matches_disk_exactly() {
    // On every platform, even where the file system ignores letter case or trailing dots.
    for (path, why) in [
        (
            "LIB/h.star",
            ".oughta/rigs/x/LIB/h.star doesn't exist; .oughta/rigs/x/lib/h.star does, and names must match exactly on every platform",
        ),
        (
            "lib/H.star",
            ".oughta/rigs/x/lib/H.star doesn't exist; .oughta/rigs/x/lib/h.star does, and names must match exactly on every platform",
        ),
        (
            "shared:Util.star",
            ".oughta/shared/Util.star doesn't exist; .oughta/shared/util.star does, and names must match exactly on every platform",
        ),
        (
            "rig:meta",
            ".oughta/rigs/meta/rig.star doesn't exist; .oughta/rigs/meta/Rig.star does, and names must match exactly on every platform",
        ),
        ("lib/h.star.", ".oughta/rigs/x/lib/h.star. doesn't exist"),
    ] {
        let dir = pair(
            &format!(
                "load(\"{path}\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            PASS_PROBE,
        );
        let p = dir.path();
        write(p, ".oughta/rigs/x/lib/h.star", "H = 1\n");
        write(p, ".oughta/shared/util.star", "H = 1\n");
        std::fs::remove_file(p.join(".oughta/rigs/meta/rig.star")).unwrap();
        write(p, ".oughta/rigs/meta/Rig.star", "H = 1\n");
        let text = status_text(p);
        assert_eq!(drift_of(p, "x"), "BROKEN", "{path}: {text}");
        assert!(text.contains(why), "{path}: {text}");
    }
}

#[test]
fn rig_ignored_files_not_loaded() {
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/local.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
    );
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/local.star", "H = 1\n");
    write(p, ".gitignore", "local.star\n");
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(
            ".oughta/rigs/x/lib/local.star is matched by a .gitignore, so it's outside the hashed set"
        ),
        "{text}"
    );
}

#[test]
fn rig_each_file_evaluated_once() {
    let dir = unlocked(
        "always",
        "load(\"lib/a.star\", \"A\")\nload(\"lib/b.star\", \"B\")\nload(\"lib/c.star\", \"C\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"%s %s %s\" % (A, B, C))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/c.star\", \"C\")\nA = \"a\" + C\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/c.star\", \"C\")\nB = \"b\" + C\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/c.star",
        "print(\"c evaluated\")\nC = \"c\"\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "ac bc c".into()));
    let printed = read(p, ".oughta/rigs/x/state/last.output");
    assert_eq!(printed.matches("c evaluated").count(), 1, "{printed}");
}

#[test]
fn rig_load_loop_names_file() {
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/a.star\", \"A\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
    );
    let p = dir.path();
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
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains("load loop: `lib/a.star` is already being loaded"),
        "{text}"
    );
    // A rig loading itself by name.
    assert_broken(
        "always",
        &format!(
            "load(\"rig:x\", \"H\")\nH = 1\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
        "load loop: `rig:x` is already being loaded",
    );
}

#[test]
fn rig_store_record_from_loaded_file() {
    let dir = unlocked(
        "always",
        "load(\"lib/store.star\", \"Store\")\n\ndef probe(ctx: Context[Store]) -> Verdict:\n    s = ctx.read_store()\n    n = 0\n    if s != None:\n        n = s.n\n    ctx.write_store(Store(n = n + 1))\n    return Verdict.Fail(\"n=%d\" % n)\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/store.star",
        "Store = record(n = int)\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=0");
    assert_eq!(verdict(p, &[]).1, "n=1");
    assert_eq!(verdict(p, &[]).1, "n=2");
}

// ---- Context ----

#[test]
fn rig_context_type_argument() {
    assert_broken(
        "always",
        "def probe(ctx: Context[\"a\"]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        ".oughta/rigs/x/rig.star:1: ",
    );
    assert_broken(
        "always",
        "T = 1\n\ndef probe(ctx: Context[T]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        ".oughta/rigs/x/rig.star:3: ",
    );
}

#[test]
fn rig_run_command_arguments_checked() {
    for member in ["run_command", "run_command_as_verdict"] {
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
        for timeout in ["0", "-5", "any_of(\"5\")", "any_of(1.5)", "any_of(True)"] {
            cases.push((
                format!("[\"git\", \"--version\"], timeout_in_ms = {timeout}"),
                format!(
                    "ctx.{member}: timeout_in_ms must be a positive integer, at most 2147483647"
                ),
            ));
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
    // A timeout of None is no timeout of its own.
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    r = ctx.run_command([\"git\", \"--version\"], timeout_in_ms = None)\n    return Verdict.Fail(\"ok %s\" % r.is_ok)",
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).1, "ok True");
}

#[test]
fn rig_run_command_capped_by_function_limit() {
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n    r = ctx.run_command({}, timeout_in_ms = 60000)\n    return Verdict.Fail(\"the probe went on after the command: %s\" % r)\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 1000)\n",
        sleep_30()
    );
    let dir = setup("always", &rig);
    let start = Instant::now();
    assert_eq!(verdict(dir.path(), &[]), ("ERROR".into(), "timeout".into()));
    assert!(start.elapsed() < Duration::from_secs(20));
}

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

#[test]
fn arguments_reach_the_program_as_given() {
    // git prints its arguments back, quoted for sh: no shell expanded, split or joined them.
    let body = "    out = ctx.run_command([\"git\", \"rev-parse\", \"--sq-quote\", \"a b\", \"*\", \"$HOME\", \"|\", \"\\\"q\\\"\", \"%PATH%\", \"it's\", \"\", \"x\\\\\"])\n    return Verdict.Fail(out.value.standard_output.strip())";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "FAIL".into(),
            r#"'a b' '*' '$HOME' '|' '"q"' '%PATH%' 'it'\''s' '' 'x\'"#.into()
        )
    );
}

#[test]
fn rig_read_file_messages() {
    let body = "    out = []\n    for path in [\"data/missing.txt\", \"data/binary.bin\", \"data\"]:\n        out.append(ctx.read_file(path).error.message)\n    return Verdict.Fail(\" | \".join(out))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    std::fs::create_dir_all(p.join("data")).unwrap();
    std::fs::write(p.join("data/binary.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    let (v, reason) = verdict(p, &[]);
    assert_eq!(v, "FAIL");
    assert!(
        reason.starts_with(
            "data/missing.txt not found | data/binary.bin is not UTF-8 text | couldn't read data: "
        ),
        "{reason}"
    );
    // The OS error follows, in the OS's own words.
    let os_error = reason.split("couldn't read data: ").nth(1).unwrap_or("");
    assert!(!os_error.trim().is_empty(), "{reason}");
    assert_error(
        &probe_rig(
            "",
            "    ctx.read_file(\"../x.txt\")\n    return Verdict.Pass",
        ),
        "ctx.read_file takes a path relative to the project root, without `..`: `../x.txt`",
    );
}

#[test]
fn rig_create_ctx_for_rig_errors() {
    for (call, why) in [
        (
            "ctx.create_ctx_for_rig(\"t\")",
            "`t` is not a concrete ought in the spec",
        ),
        (
            "ctx.create_ctx_for_rig(\"nope\")",
            "`nope` is not a concrete ought in the spec",
        ),
        (
            "ctx.create_ctx_for_rig(\"x\", subject_root = \"copy\")",
            "subject_root must be an absolute path",
        ),
    ] {
        assert_error(
            &probe_rig("", &format!("    {call}\n    return Verdict.Pass")),
            why,
        );
    }
}

#[test]
fn rig_created_context_mirrors_the_target() {
    let x = "S = record(n = int)\n\ndef probe(ctx: Context[S]) -> Verdict:\n    ctx.write_store(S(n = 5))\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let meta = "def probe(ctx: Context) -> Verdict:\n    c = ctx.create_ctx_for_rig(\"x\")\n    s = c.read_store()\n    return Verdict.Fail(\"%s %s %s %s\" % (c.previous_reading.verdict_kind == Verdict.Fail, type(s), s[\"n\"], c.current_time.unix_time_in_ms == ctx.current_time.unix_time_in_ms))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = pair(x, meta);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    run_row(p, "x", &["x"], &[]);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["reason"], "True dict 5 True", "{row}");
    // It runs within the caller's time limit.
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!(
            "def probe(ctx: Context) -> Verdict:\n    ctx.create_ctx_for_rig(\"x\").run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 1000)\n",
            sleep_30()
        ),
    );
    assert_eq!(lock(p, &["meta"]).0, 0);
    let start = Instant::now();
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(
        (&row["verdict"], &row["reason"]),
        (&"ERROR".into(), &"timeout".into()),
        "{row}"
    );
    assert!(start.elapsed() < Duration::from_secs(20));
    // With NAME's rig loaded, the store reads and writes as NAME's own type, so NAME's functions
    // work on it: a record stays a record, and writing one (discarded) is no error.
    let x = "S = record(n = int)\n\ndef probe(ctx: Context[S]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store(S(n = 5))\n    if s != None:\n        return Verdict.Fail(\"stored %s\" % s)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: Context) -> Verdict:\n    return other(ctx.create_ctx_for_rig(\"x\"))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = pair(x, meta);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["verdict"], "PASS", "{row}");
    run_row(p, "x", &["x"], &[]);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(
        (&row["verdict"], &row["reason"]),
        (&"FAIL".into(), &"stored record[S](n=5)".into()),
        "{row}"
    );
}

#[test]
fn rig_created_context_in_drill_sees_no_state() {
    let x = "def probe(ctx: Context[int]) -> Verdict:\n    ctx.write_store(5)\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let meta = "def seen(ctx: Context) -> bool:\n    c = ctx.create_ctx_for_rig(\"x\")\n    return c.read_store() != None or c.previous_reading != None\n\n\
def probe(ctx: Context) -> Verdict:\n    if seen(ctx):\n        return Verdict.Fail(\"saw x's state\")\n    return Verdict.Pass\n\n\
def case(ctx: Context, param: bool) -> Verdict:\n    if param and not seen(ctx):\n        return Verdict.Pass\n    return Verdict.Fail(\"saw x's state, or param is False\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(True, Verdict.Pass), (False, Verdict.Fail)])\n";
    let dir = pair(x, meta);
    let p = dir.path();
    run_row(p, "x", &["x", "--drift", "MISSING"], &[]);
    assert!(p.join(".oughta/rigs/x/state/store.json").exists());
    assert_eq!(lock(p, &[]).0, 0);
    run_row(p, "x", &["x"], &[]);
    // A reading sees x's state; a drill and lock's drill gate don't.
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["reason"], "saw x's state", "{row}");
    let (code, out) = drill(p, &["meta"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("DRILL PASS"), "{out}");
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!("{meta}# changed\n"),
    );
    let (code, out) = lock(p, &["meta"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn rig_values_print_readably() {
    let body = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\" | \".join([str(Verdict.Fail(\"why\")), str(Verdict.Pass), str(Verdict.Unknown), str(ok), str(missing), str(ctx), str(Rig()), str(ctx.current_time)]))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]).1,
        "Verdict.Fail(\"why\") | Verdict.Pass | Verdict.Unknown | Ok(…) | Err(NotFound: command `no-such-command-oughta` not found on PATH) | Context(x) | Rig(…) | Time(…)"
    );
}

// ---- verdict values ----

#[test]
fn rig_blank_reason_is_error() {
    for (call, why) in [
        (
            "Verdict.Fail(\"   \")",
            "Verdict.Fail needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Unknown(\"\")",
            "Verdict.Unknown needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Fail(any_of(1))",
            "Verdict.Fail takes a reason string",
        ),
        (
            "Verdict.Unknown(\"  \t\")",
            "Verdict.Unknown needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Unknown(any_of(1))",
            "Verdict.Unknown takes a reason string",
        ),
    ] {
        assert_error(&probe_rig("", &format!("    return {call}")), why);
    }
}

#[test]
fn rig_uncalled_kind_is_not_a_verdict() {
    // Seen by the typechecker: BROKEN.
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Fail"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Fail(Verdict.Unknown.reason)"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    if Verdict.Fail.kind == Verdict.Fail:\n        return Verdict.Pass\n    return Verdict.Pass",
        ),
        "BROKEN",
    );
    // Not seen: no .kind or .reason either.
    for read in [
        "any_of(Verdict.Unknown).kind",
        "any_of(Verdict.Fail).reason",
    ] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    v = {read}\n    return Verdict.Fail(\"read %s\" % v)"),
            ),
        );
        assert_eq!(verdict(dir.path(), &[]).0, "ERROR", "{read}");
    }
    // Not seen: ERROR, saying what to return.
    for kind in ["Fail", "Unknown"] {
        assert_error(
            &probe_rig("", &format!("    return any_of(Verdict.{kind})")),
            &format!(
                "returned the kind Verdict.{kind} instead of a verdict: return Verdict.{kind}(\"reason\")"
            ),
        );
    }
}

#[test]
fn rig_verdict_equality() {
    let body = "    a = Verdict.Fail(\"a\")\n    return Verdict.Fail(\"%s %s %s %s %s %s\" % (a == Verdict.Fail(\"a\"), a == Verdict.Fail(\"b\"), a == Verdict.Unknown(\"a\"), Verdict.Pass == Verdict.Pass, any_of(Verdict.Fail) == Verdict.Unknown, a == any_of(\"a\")))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]).1,
        "True False False True False False"
    );
}

#[test]
fn rig_wrong_return_type_at_runtime() {
    let cue = format!(
        "{ANY_OF}def cue(ctx: Context) -> bool:\n    return any_of(\"yes\")\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    );
    let dir = setup("hourly", &cue);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR");
    assert!(
        reason.contains(
            "Value `yes` of type `string` does not match the type annotation `bool` for return type"
        ),
        "{reason}"
    );
    assert_error(
        &probe_rig("", "    return any_of(1)"),
        "Value `1` of type `int` does not match the type annotation `Verdict` for return type",
    );
}

// ---- drill cases ----

#[test]
fn rig_drill_case_expected_kinds() {
    let body = "    return judge(param)";
    for (cases, why) in [
        (
            "[(3, Verdict.Pass), (42, Verdict.Error)]",
            "drill case 2: expected must be Verdict.Pass, Verdict.Fail or Verdict.Unknown, not `Verdict.Error`",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"x\"))]",
            "drill case 2: expected must be Verdict.Pass",
        ),
        (
            "((3, Verdict.Pass), (42, Verdict.Fail))",
            "drill_probe cases must be a list of (input, expected) pairs",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Fail, 1)]",
            "drill case 2 must be an (input, expected) pair",
        ),
    ] {
        assert_broken("always", &drill_rig(body, cases), why);
    }
    // Unknown is a kind a case can expect.
    let rig = drill_rig(
        "    if param < 0:\n        return Verdict.Unknown(\"no reading\")\n    return judge(param)",
        "[(3, Verdict.Pass), (42, Verdict.Fail), (-1, Verdict.Unknown)]",
    );
    let dir = unlocked("always", &rig);
    let (_, out) = drill(dir.path(), &["--drift", "MISSING"]);
    assert!(out.contains("DRILL PASS"), "{out}");
}

#[test]
fn rig_drill_mismatch_shows_reason() {
    let dir = unlocked(
        "always",
        &drill_rig(
            "    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]",
        ),
    );
    let p = dir.path();
    let (_, out) = drill(p, &["--drift", "MISSING"]);
    assert!(
        out.contains("case 2: expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(out.contains("case 3: expected Fail, got Pass\n"), "{out}");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("drill case 2 expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
}

#[test]
fn rig_drill_error_stops_the_drill() {
    let dir = unlocked(
        "always",
        &drill_rig(
            "    print(\"case %d\" % param)\n    if param == 3:\n        fail(\"broken logic\")\n    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Fail)]",
        ),
    );
    let p = dir.path();
    let (_, out) = drill(p, &["--drift", "MISSING"]);
    assert!(
        out.contains("ERROR") && out.contains("broken logic"),
        "{out}"
    );
    assert!(!out.contains("DRILL"), "{out}");
    assert!(out.contains("case 3") && !out.contains("case 42"), "{out}");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(out.contains("its drill probe couldn't run: "), "{out}");
    assert!(out.contains("broken logic"), "{out}");
    // Out of time: drill timeout.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig(
            "    n = 0\n    for i in range(1000000000):\n        n += i\n    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Fail)]",
        ),
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("its drill probe couldn't run: drill timeout"),
        "{out}"
    );
}

// ---- the docs ----

/// The complete rig examples in a help topic: its Python blocks that define `main()`.
fn rig_examples(topic: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    text.split("```python\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap().to_string())
        .filter(|block| block.contains("def main() -> Rig:"))
        .collect()
}

#[test]
fn rig_doc_examples_are_valid_rigs() {
    let rig = rig_examples("rig");
    let cues = rig_examples("guide/cues-and-probes");
    let meta = rig_examples("guide/meta-oughts");
    // The contract's first example is complete, indented under a list item; its cue examples
    // leave out the probe.
    let contract: Vec<String> = rig_examples("contract")
        .into_iter()
        .filter(|block| !block.contains("# probe not shown"))
        .map(|block| {
            block
                .lines()
                .map(|line| line.strip_prefix("  ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect();
    assert_eq!(
        (rig.len(), cues.len(), meta.len(), contract.len()),
        (1, 1, 1, 1)
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/docs.yaml",
        "intent: The docs' examples.\n\n\
domain_has_no_framework_imports:\n  intent: Code in src/domain/ never imports from the web framework or the database driver.\n  when: whenever a file in src/domain/ changes\n\n\
greenhouse_humidity:\n  intent: Greenhouse humidity is between 60% and 80%.\n  when: every 15 minutes\n\n\
domain_imports_check_can_fail:\n  intent: The probe of domain_has_no_framework_imports fails on a copy of the code with a forbidden import added to src/domain/.\n  when: whenever the rig of domain_has_no_framework_imports changes\n\n\
foo_value_at_most_ten:\n  intent: The value foo reports is at most 10.\n  when: whenever foo changes\n",
    );
    write(
        p,
        ".oughta/rigs/domain_has_no_framework_imports/rig.star",
        &rig[0],
    );
    write(p, ".oughta/rigs/greenhouse_humidity/rig.star", &cues[0]);
    write(
        p,
        ".oughta/rigs/domain_imports_check_can_fail/rig.star",
        &meta[0],
    );
    write(
        p,
        ".oughta/rigs/foo_value_at_most_ten/rig.star",
        &contract[0],
    );
    let text = status_text(p);
    for name in [
        "domain_has_no_framework_imports",
        "greenhouse_humidity",
        "domain_imports_check_can_fail",
        "foo_value_at_most_ten",
    ] {
        assert_eq!(drift_of(p, name), "MISSING", "{name}: {text}");
    }
    // Locking runs their drill cases, which must all get their expected kinds.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");

    // The example in `oughta help rig` does what its comments say, in a git repository.
    let name = "domain_has_no_framework_imports";
    // Whether the probe ran (`read`) or the cue skipped it (`skipped`), the verdict, the reason.
    let reading = |p: &Path| {
        let (_, row) = run_row(p, name, &[name], &[]);
        let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
        (text("result"), text("verdict"), text("reason"))
    };
    let pass = ("read".to_string(), "PASS".to_string(), String::new());
    let skipped = ("skipped".to_string(), "PASS".to_string(), String::new());
    let fail = |why: &str| ("read".to_string(), "FAIL".to_string(), why.to_string());
    let clean = "from decimal import Decimal\n";
    write(p, "src/domain/order.py", clean);
    git(p, &["init", "-q"]);
    git(p, &["add", "src"]);
    git(p, &["commit", "-q", "-m", "order"]);
    // Never checked: the cue fires.
    assert_eq!(reading(p), pass);
    // Passed, nothing changed: it skips.
    assert_eq!(reading(p), skipped);
    // An untracked file fires it, and the probe names the import.
    write(p, "src/domain/user.py", "from flask import request\n");
    assert_eq!(reading(p), fail("src/domain/user.py imports flask"));
    // Not passing: it fires again with nothing changed.
    assert_eq!(reading(p), fail("src/domain/user.py imports flask"));
    std::fs::remove_file(p.join("src/domain/user.py")).unwrap();
    assert_eq!(reading(p), pass);
    // An uncommitted change fires it.
    write(p, "src/domain/order.py", "import sqlalchemy.orm\n");
    assert_eq!(reading(p), fail("src/domain/order.py imports sqlalchemy"));
    // So does a revert in the working tree, once passing again.
    write(p, "src/domain/order.py", clean);
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    // A new commit fires it, and every import found is named.
    write(
        p,
        "src/domain/user.py",
        "from flask import request\nimport sqlalchemy\n",
    );
    git(p, &["add", "src"]);
    git(p, &["commit", "-q", "-m", "user"]);
    assert_eq!(
        reading(p),
        fail("src/domain/user.py imports flask; src/domain/user.py imports sqlalchemy")
    );
}

/// `git ARGS` in `dir`, which must succeed.
fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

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

#[test]
fn context_type_argument_wording() {
    assert_broken(
        "always",
        &format!(
            "X = Context[5]\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
        ".oughta/rigs/x/rig.star:1: Context[...] takes the store's type, not `5`",
    );
}

#[test]
fn probe_timeout_wording() {
    for timeout in ["0", "-1"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = {timeout})\n"
            ),
            "main(): .oughta/rigs/x/rig.star:5: timeout_in_ms must be a positive integer",
        );
    }
}

#[test]
fn fixed_time_limits_apply() {
    let spin = "def spin() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\n";
    let within = |took: Duration, low_ms: u64, high_ms: u64| {
        assert!(
            took >= Duration::from_millis(low_ms) && took < Duration::from_millis(high_ms),
            "{took:?}"
        );
    };
    // A cue is stopped after 1 second.
    let dir = setup(
        "hourly",
        &format!(
            "{spin}def cue(ctx: Context) -> bool:\n    return spin() > 0\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        ),
    );
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(row["verdict"], "ERROR", "{row}");
    let cue_ms = row["cue_ms"].as_u64().unwrap_or(0);
    within(Duration::from_millis(cue_ms), 1000, 2000);
    // A drill is stopped after 5 seconds.
    let dir = unlocked(
        "always",
        &format!(
            "{spin}{PASS_PROBE}\ndef case(ctx: Context, param: int) -> Verdict:\n    spin()\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(3, Verdict.Pass), (5, Verdict.Fail)])\n"
        ),
    );
    let start = Instant::now();
    let (code, out) = drill(dir.path(), &["--drift", "MISSING"]);
    within(start.elapsed(), 4900, 15000);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("drill timeout"), "{out}");
    // A probe is stopped at its timeout_in_ms.
    let dir = setup(
        "always",
        &format!(
            "{spin}def probe(ctx: Context) -> Verdict:\n    spin()\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 2000)\n"
        ),
    );
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(
        (row["verdict"].as_str(), row["reason"].as_str()),
        (Some("ERROR"), Some("timeout")),
        "{row}"
    );
    within(
        Duration::from_millis(row["probe_ms"].as_u64().unwrap_or(0)),
        2000,
        3000,
    );
}

#[test]
fn probe_limit_starts_at_the_probe() {
    // Loading the rig, main() and the cue take far longer than the probe's 100 ms: the cue waits
    // 300 ms for a command it stops; the probe itself returns at once.
    let sleep = common::sleep_cmd(5);
    let rig = format!(
        "def busy(n: int) -> int:\n    t = 0\n    for i in range(n):\n        t += i\n    return t\n\n\
def cue(ctx: Context) -> bool:\n    ctx.run_command({sleep}, timeout_in_ms = 300)\n    return busy(10000) >= 0\n\n\
def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    busy(60000)\n    return Rig().cue(cue).probe(probe, timeout_in_ms = 100)\n"
    );
    let dir = setup("when asked", &rig);
    let (_, row) = run_row(dir.path(), "x", &[], &[]);
    assert_eq!(row["verdict"], "PASS", "{row}");
    assert!(
        row["cue_ms"].as_u64().is_some_and(|ms| ms >= 300),
        "the cue took longer than the probe's limit: {row}"
    );
}
