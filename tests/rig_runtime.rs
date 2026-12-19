//! Rig behaviors: the builder, injected parameters, runtime checks of values the typechecker
//! can't see, print() output, drill results and commands.

mod common;

use std::path::Path;

use common::{drift_of, lock, oughta, setup, unlocked, write};
use serde_json::Value;

/// Hides a value's type from the static typechecker, so the check happens at runtime.
const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

/// A rig for `when: always` whose probe takes `params` after `ctx` and runs `body`.
fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: Context{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// `oughta COMMAND x --format json` with `env`: the row of `x`.
fn row(p: &Path, command: &str, args: &[&str], env: &[(&str, &str)]) -> Value {
    let mut cmd = oughta(p);
    cmd.args([command, "x"])
        .args(args)
        .args(["--format", "json"]);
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
    v["oughts"][0].clone()
}

/// The verdict and reason of `x` after one run.
fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let r = row(p, "run", &[], env);
    (
        r["verdict"].as_str().unwrap_or("").to_string(),
        r["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with `why` in the status output.
fn assert_broken(when: &str, rig: &str, why: &str) {
    let dir = unlocked(when, rig);
    let p = dir.path();
    let out = oughta(p).arg("status").output().unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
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

const PASS_PROBE: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n";

/// A rig whose drill probe judges `param` (over 10 fails) against `cases`.
fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
{PASS_PROBE}\n\
def case(ctx: Context, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

// ---- the builder ----

#[test]
fn rig_methods_return_new_rig() {
    // A method's result dropped: the Rig it was called on has no probe.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig()\n    r.probe(probe)\n    return r\n"
        ),
        "the rig has no probe",
    );
    // The original stays without a probe, so giving it one again isn't a second call.
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig()\n    with_probe = r.probe(probe)\n    r.probe(probe)\n    return with_probe\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // The same for .cue: a dropped result adds no cue.
    assert_broken(
        "hourly",
        &format!(
            "def cue(ctx: Context) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    r = Rig().probe(probe)\n    r.cue(cue)\n    return r\n"
        ),
        "the rig has no cue",
    );
    // And for .drill_probe: called twice on the original, never twice on one Rig, and the
    // returned Rig has no drill cases (they would fail, and the lock with them).
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: Context, param: int) -> Verdict:\n    return Verdict.Fail(\"ran\")\n\ndef main() -> Rig:\n    r = Rig().probe(probe)\n    r.drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n    r.drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n    return r\n"
        ),
    );
    let out = oughta(dir.path()).arg("drill").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}

#[test]
fn build_errors_say_the_fix() {
    let main = |body: &str| format!("{PASS_PROBE}\ndef main() -> Rig:\n    return {body}\n");
    assert_broken(
        "always",
        PASS_PROBE,
        "rig.star has no main(); it must return the rig: `def main() -> Rig:`",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> int:\n    return 1\n"),
        "main() must return a Rig, not `1`",
    );
    assert_broken(
        "always",
        &main("Rig()"),
        "the rig has no probe: add .probe(function) in main()",
    );
    let cue = "def cue(ctx: Context) -> bool:\n    return True\n\n";
    assert_broken(
        "always",
        &format!("{cue}{}", main("Rig().cue(cue).probe(probe)")),
        "the rig has a cue, but its ought's when is `always`: remove .cue(...)",
    );
    assert_broken(
        "hourly",
        &main("Rig().probe(probe)"),
        "the rig has no cue, but its ought's when isn't `always`: add .cue(function)",
    );
    assert_broken(
        "always",
        &main("Rig().probe(probe).probe(probe)"),
        "Rig.probe is called twice; each method at most once",
    );
}

// ---- parameters ----

#[test]
fn optional_env_var_default() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_P2B_OPTIONAL: str = \"default\"",
            "    return Verdict.Fail(OUGHTA_P2B_OPTIONAL)",
        ),
    );
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "default".into()));
    assert_eq!(
        verdict(p, &[("OUGHTA_P2B_OPTIONAL", "set")]),
        ("FAIL".into(), "set".into())
    );
}

#[test]
fn unmatched_parameter_wording() {
    assert_broken(
        "always",
        &probe_rig(", value: str", "    return Verdict.Pass"),
        "parameter `value` of the probe `probe` matches nothing: oughta passes only `ctx` and UPPERCASE environment variables",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: Context, param: int, other: str) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
        "parameter `other` of the drill probe `case` matches nothing: oughta passes only `ctx`, `param` and UPPERCASE environment variables",
    );
}

// ---- runtime checks ----

#[test]
fn ctx_member_arguments_checked() {
    for (call, why) in [
        (
            "c.read_file(\"a\", \"b\")",
            "ctx.read_file takes at most 1 argument",
        ),
        (
            "c.run_command([\"git\"], 1000, 2)",
            "ctx.run_command takes at most 2 arguments",
        ),
        (
            "c.read_file(where = \"a\")",
            "ctx.read_file has no parameter `where`",
        ),
        (
            "c.run_command([\"git\"], 1000, timeout_in_ms = 1000)",
            "ctx.run_command got `timeout_in_ms` twice",
        ),
        // First arguments are position-only, as the typechecker has them.
        (
            "c.read_file(path = \"a\")",
            "ctx.read_file takes `path` by position, not by name",
        ),
        (
            "c.read_file(\"a\", path = \"a\")",
            "ctx.read_file takes `path` by position, not by name",
        ),
        (
            "c.run_command(arguments = [\"git\"])",
            "ctx.run_command takes `arguments` by position, not by name",
        ),
        (
            "c.run_command_as_verdict(arguments = [\"git\"])",
            "ctx.run_command_as_verdict takes `arguments` by position, not by name",
        ),
        (
            "c.write_store(value = 1)",
            "ctx.write_store takes `value` by position, not by name",
        ),
        (
            "c.create_ctx_for_rig(name = \"x\")",
            "ctx.create_ctx_for_rig takes `name` by position, not by name",
        ),
        ("c.read_file()", "ctx.read_file needs `path`"),
        ("c.read_file(1)", "ctx.read_file takes a path string"),
        (
            "c.create_ctx_for_rig(1)",
            "ctx.create_ctx_for_rig takes an ought name",
        ),
        (
            "c.create_ctx_for_rig(\"x\", subject_root = 1)",
            "subject_root must be a string",
        ),
    ] {
        assert_error(
            &probe_rig(
                "",
                &format!("    c = any_of(ctx)\n    {call}\n    return Verdict.Pass"),
            ),
            why,
        );
    }
}

#[test]
fn store_write_checked_at_runtime() {
    let rig = |store: &str, value: &str| {
        format!(
            "{ANY_OF}def helper() -> int:\n    return 1\n\ndef probe(ctx: Context[{store}]) -> Verdict:\n    ctx.write_store(any_of({value}))\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    assert_error(
        &rig("int", "\"seven\""),
        "ctx.write_store takes the store's type int, not `\"seven\"`",
    );
    assert_error(
        &rig("typing.Any", "helper"),
        "the store must be JSON-compatible: ",
    );
}

#[test]
fn store_ints_of_any_size_read_back() {
    for value in [
        "1180591620717411303424",
        "-1180591620717411303424",
        "18446744073709551615",
        "-9223372036854775808",
    ] {
        let body = format!(
            "    s = ctx.read_store()\n    ctx.write_store({value})\n    return Verdict.Fail(\"got %s\" % repr(s))"
        );
        let dir = setup("always", &probe_rig("[int]", &body));
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{value}");
        assert_eq!(verdict(p, &[]).1, format!("got {value}"), "{value}");
    }
}

#[test]
fn store_nesting_limited_to_100_levels() {
    // Lists, tuples, dicts and records each count as a level.
    let rig = |depth: usize| {
        format!(
            "Box = record(inner = typing.Any)\n\n# Typed Any, so the typechecker's type for x doesn't grow with each wrapping.\ndef wrap(x: typing.Any, i: int) -> typing.Any:\n    if i % 4 == 0:\n        return [x]\n    elif i % 4 == 1:\n        return {{\"k\": x}}\n    elif i % 4 == 2:\n        return Box(inner = x)\n    return (x,)\n\ndef nest(n: int) -> typing.Any:\n    x = []\n    for i in range(n):\n        x = wrap(x, i)\n    return x\n\ndef probe(ctx: Context[typing.Any]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store(nest({}))\n    return Verdict.Fail(\"same %s\" % (s == nest({})))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
            depth - 1,
            depth - 1
        )
    };
    // 100 levels are kept, with the tuples read back as lists.
    let dir = setup("always", &rig(100).replace("(x,)", "[x]"));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "same False");
    assert_eq!(verdict(p, &[]).1, "same True");
    // More is ERROR, never a crash, even for a list holding itself.
    let why = "ctx.write_store: the value nests more than 100 levels deep (lists, tuples, dicts and records); the store keeps at most 100";
    assert_error(&rig(101), why);
    assert_error(&rig(10_000), why);
    assert_error(
        &probe_rig(
            "[typing.Any]",
            "    x = []\n    x.append(x)\n    ctx.write_store(x)\n    return Verdict.Pass",
        ),
        why,
    );
    // Also when the value isn't of the store's type: the nesting is checked first, so a value
    // too deep to print is never printed.
    assert_error(
        &probe_rig(
            "[int]",
            "    x = []\n    for i in range(200000):\n        x = [x]\n    ctx.write_store(any_of(x))\n    return Verdict.Pass",
        ),
        why,
    );
}

#[test]
fn store_write_refuses_what_wouldnt_read_back() {
    let rig = |store: &str, value: &str| {
        format!(
            "def probe(ctx: Context[{store}]) -> Verdict:\n    ctx.write_store({value})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    // JSON keys are strings and JSON has no tuples: these would read back as None or changed.
    for (store, value) in [
        ("dict[int, str]", "{1: \"a\"}"),
        ("list[dict[int, str]]", "[{1: \"a\"}]"),
        ("typing.Any", "{1: \"a\"}"),
        ("typing.Any", "(1, 2)"),
    ] {
        assert_error(&rig(store, value), "the store must be JSON-compatible: ");
    }
    // What would read back as another record, as read_store would give it, is refused too.
    let records = "Pair = record(a = int)
Twin = record(a = int)

";
    for (store, value, shown, back) in [
        (
            "typing.Any",
            "{\"a\": 1}",
            "{\"a\": 1}",
            "record[Pair](a=1)",
        ),
        (
            "Pair | Twin",
            "Twin(a = 1)",
            "record[Twin](a=1)",
            "record[Pair](a=1)",
        ),
    ] {
        assert_error(
            &format!("{records}{}", rig(store, value)),
            &format!("the store must be JSON-compatible: `{shown}` would read back as `{back}`"),
        );
    }
    // JSON has no NaN or infinity: they would read back as None.
    for value in ["float(\"nan\")", "float(\"inf\")", "-float(\"inf\")"] {
        assert_error(&rig("float", value), "the store must be JSON-compatible: ");
    }
    // What JSON keeps is written, floats and None included.
    let dir = setup("always", &rig("dict[str, list[int]]", "{\"a\": [1, 2]}"));
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    let dir = setup("always", &rig("list[float | None]", "[1.5, None]"));
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // However many records it holds, even with another record type to rule out for each.
    let many = "F = record(path = str, size = int)\nG = record(path = str)\n\ndef probe(ctx: Context[list[F]]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store([F(path = \"f%d\" % i, size = i) for i in range(30000)])\n    if s == None:\n        return Verdict.Fail(\"nothing stored\")\n    return Verdict.Fail(\"read %d %s\" % (len(s), s[-1]))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", many);
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "nothing stored");
    assert_eq!(
        verdict(p, &[]).1,
        "read 30000 record[F](path=\"f29999\", size=29999)"
    );
}

#[test]
fn returning_verdict_error() {
    assert_error(
        &probe_rig("", "    return any_of(Verdict.Error)"),
        "returned Verdict.Error, which a rig can't return: return Verdict.Fail(\"reason\") or Verdict.Unknown(\"reason\")",
    );
}

#[test]
fn uncallable_verdicts_at_runtime() {
    for (call, why) in [
        (
            "any_of(Verdict.Pass)(\"why\")",
            "Verdict.Pass can't be called: return Verdict.Pass",
        ),
        (
            "any_of(Verdict.Error)(\"why\")",
            "Verdict.Error can't be called",
        ),
        (
            "any_of(Verdict.Fail(\"one\"))(\"two\")",
            "Verdict.Fail can't be called",
        ),
    ] {
        assert_error(&probe_rig("", &format!("    return {call}")), why);
    }
}

#[test]
fn timeout_reason() {
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let rig = format!(
        "def probe(ctx: Context) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 200)\n"
    );
    let dir = setup("always", &rig);
    assert_eq!(verdict(dir.path(), &[]), ("ERROR".into(), "timeout".into()));
}

// ---- the language ----

#[test]
fn helper_functions_typed() {
    // A function nested in another one.
    assert_broken(
        "always",
        "def probe(ctx: Context) -> Verdict:\n    def inner(n) -> int:\n        return n\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "parameter `n` of `inner` has no type annotation",
    );
    // A function in a shared file.
    let dir = unlocked(
        "always",
        "load(\"shared:h.star\", \"helper\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/shared/h.star",
        "def helper(n: int):\n    return n\n",
    );
    let out = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(".oughta/shared/h.star:1: `helper` has no return type"),
        "{text}"
    );
}

#[test]
fn rig_globals() {
    let dir = setup(
        "always",
        "Pair = record(a = int, b = field(int, default = 2))\n\ndef show(v: typing.Any) -> str:\n    return str(v)\n\ndef probe(ctx: Context) -> Verdict:\n    print(\"printed\")\n    p = Pair(a = 1)\n    j = json.encode({\"a\": json.decode(\"[1]\")[0]})\n    return Verdict.Fail(\"%d %d %s %s\" % (p.a, p.b, show(1), j))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let r = row(dir.path(), "run", &[], &[]);
    assert_eq!(r["reason"], "1 2 1 {\"a\":1}");
    assert_eq!(r["output"], "printed\n");
    for missing in ["struct(a = 1)", "enum(\"a\", \"b\")", "partial(str, 1)"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: Context) -> Verdict:\n    v = {missing}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "not found",
        );
    }
}

// ---- output ----

#[test]
fn reading_output_in_order() {
    let rig = "print(\"top\")\n\n\
def cue(ctx: Context) -> bool:\n    print(\"cue\")\n    return True\n\n\
def probe(ctx: Context) -> Verdict:\n    print(\"probe\")\n    return Verdict.Fail(\"f\")\n\n\
def case(ctx: Context, param: int) -> Verdict:\n    print(\"case %d\" % param)\n    if param > 1:\n        return Verdict.Fail(\"big\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    print(\"main\")\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = setup("hourly", rig);
    let p = dir.path();
    let r = row(p, "run", &[], &[]);
    assert_eq!(r["verdict"], "FAIL", "{r}");
    assert_eq!(r["output"], "top\nmain\ncue\nprobe\n");
    let r = row(p, "drill", &[], &[]);
    assert_eq!(r["drill"], "DRILL PASS", "{r}");
    assert_eq!(r["output"], "top\nmain\ncase 1\ncase 2\n");
}

// ---- drill results ----

#[test]
fn mismatch_kind_names() {
    let dir = unlocked(
        "always",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]"),
    );
    let p = dir.path();
    let r = row(p, "drill", &["--drift", "MISSING"], &[]);
    assert_eq!(r["drill"], "DRILL FAIL", "{r}");
    assert_eq!(r["mismatches"][0]["expected"], "PASS");
    assert_eq!(r["mismatches"][0]["got"], "FAIL");
    assert_eq!(r["mismatches"][1]["expected"], "FAIL");
    assert_eq!(r["mismatches"][1]["got"], "PASS");
    let out = oughta(p)
        .args(["drill", "x", "--drift", "MISSING"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("case 2: expected Pass, got Fail"), "{text}");
    assert!(text.contains("case 3: expected Fail, got Pass"), "{text}");
    // Unknown, in both forms.
    let dir = unlocked(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: Context, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Unknown(\"can't tell\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    );
    let p = dir.path();
    let r = row(p, "drill", &["--drift", "MISSING"], &[]);
    assert_eq!(r["mismatches"][0]["expected"], "FAIL", "{r}");
    assert_eq!(r["mismatches"][0]["got"], "UNKNOWN", "{r}");
    let out = oughta(p)
        .args(["drill", "x", "--drift", "MISSING"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("case 2: expected Fail, got Unknown"),
        "{text}"
    );
}

#[test]
fn lock_names_first_mismatch() {
    let dir = unlocked(
        "always",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]"),
    );
    let (code, out) = lock(dir.path(), &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("drill case 2 expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(!out.contains("case 3"), "{out}");
}

// ---- commands ----

#[test]
fn minimal_environment_names_exact_on_unix() {
    let list = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    out = ctx.run_command({list}).value.standard_output\n    return Verdict.Fail(\"passed %s\" % (\"lc_oughta_lower=1\" in out))"
            ),
        ),
    );
    let (v, reason) = verdict(dir.path(), &[("lc_oughta_lower", "1")]);
    assert_eq!(v, "FAIL", "{reason}");
    // Windows names are case-insensitive, so `lc_…` is an `LC_*` variable there.
    let expected = if cfg!(windows) { "True" } else { "False" };
    assert_eq!(reason, format!("passed {expected}"));

    // The same for PATH: on Unix `path` isn't passed; on Windows `Path` is PATH, so commands are
    // found through it.
    let path = std::env::var("PATH").unwrap();
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    out = ctx.run_command({list})\n    return Verdict.Fail(\"ran %s, passed %s\" % (out.is_ok, out.is_ok and \"path=/oughta-lower\" in out.value.standard_output))"
            ),
        ),
    );
    let mut cmd = oughta(dir.path());
    cmd.args(["run", "x", "--format", "json"]);
    if cfg!(windows) {
        cmd.env_remove("PATH").env("Path", &path);
    } else {
        cmd.env("path", "/oughta-lower");
    }
    let out = cmd.output().unwrap();
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        doc["oughts"][0]["reason"], "ran True, passed False",
        "{doc}"
    );
}

/// A rig whose typechecking grows without end (starlark-rust issue 288: `x` rewrapped in a loop
/// as `[x]` and `{"k": x}`), at about 100 MB a second.
const ENDLESS_TYPECHECK: &str = "def f() -> None:\n    x = 1\n    for i in range(10):\n        if i % 2 == 0:\n            x = [x]\n        else:\n            x = {\"k\": x}\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";

#[test]
fn rig_typecheck_memory_bounded() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", ENDLESS_TYPECHECK);
    let mut child = std::process::Command::new(common::bin())
        .args(["lock", "x"])
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Without the guard oughta would use memory until the machine runs out: stop it here.
    let Some(status) = child
        .wait_timeout(std::time::Duration::from_secs(30))
        .unwrap()
    else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("oughta lock was still running after 30 s");
    };
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("E0421"), "{stderr}");
    assert!(stderr.contains("`x`"), "names the ought: {stderr}");
    assert!(
        !p.join(".oughta/oughta.lock").exists(),
        "nothing is written"
    );
}
