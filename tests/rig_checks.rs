//! Rig behaviors: the exact wording of every function and drill case check, loading, the store
//! within one reading, injected variables, what a reading records and how run shows it.

mod common;

use std::path::Path;

use common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;

/// Hides a value's type from the static typechecker, so the check happens at runtime.
const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

const PASS_PROBE: &str = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n";

/// A rig for `when: always` whose probe takes `params` after `ctx` and runs `body`.
fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: Context{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A rig for `when: always` with a passing probe and the drill probe `case` (`params` after
/// `ctx`, returning `ret`) declared with `cases`.
fn drill_rig(params: &str, ret: &str, cases: &str) -> String {
    format!(
        "{ANY_OF}{PASS_PROBE}\ndef case(ctx: Context{params}) -> {ret}:\n    return any_of(Verdict.Pass)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

/// `oughta run ARGS --format json` with `env`: the row of `x`.
fn row(p: &Path, args: &[&str], env: &[(&str, &str)]) -> Value {
    let mut cmd = oughta(p);
    cmd.args(["run", "x"]).args(args).args(["--format", "json"]);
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
    let r = row(p, &[], env);
    (
        r["verdict"].as_str().unwrap_or("").to_string(),
        r["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with exactly `why` as the reason status shows.
fn assert_broken(when: &str, rig: &str, why: &str) {
    let dir = unlocked(when, rig);
    let p = dir.path();
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{rig}\n{text}");
    assert!(
        text.lines().any(|l| l.ends_with(&format!("  {why}"))),
        "expected `{why}` for:\n{rig}\n{text}"
    );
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

// ---- checks of the rig's functions ----

#[test]
fn function_shape_wording() {
    assert_broken(
        "always",
        "def main() -> Rig:\n    return Rig().probe(\"abc\")\n",
        "the probe `\"abc\"` is not a function defined with def",
    );
    assert_broken(
        "hourly",
        &format!(
            "def due(ctx: Context, *rest: str) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n"
        ),
        "the cue `due` can't take *args or **kwargs",
    );
    assert_broken(
        "always",
        &drill_rig(", param: int, **rest: str", "Verdict", "[]"),
        "the drill probe `case` can't take *args or **kwargs",
    );
}

#[test]
fn parameter_type_wording() {
    assert_broken(
        "always",
        "def probe(ctx: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "parameter `ctx` of `probe` must be typed Context or Context[T], not int",
    );
    assert_broken(
        "always",
        &probe_rig(", OUGHTA_PORT: int", "    return Verdict.Pass"),
        "parameter `OUGHTA_PORT` of `probe` is an environment variable, so it must be typed str",
    );
}

#[test]
fn return_type_wording() {
    assert_broken(
        "hourly",
        &format!(
            "def due(ctx: Context) -> str:\n    return \"yes\"\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n"
        ),
        "the cue `due` must be declared `-> bool`, not `-> str`",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context) -> bool:\n    return True\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
        "the probe `probe` must be declared `-> Verdict`, not `-> bool`",
    );
    assert_broken(
        "always",
        &drill_rig(
            ", param: int",
            "str",
            "[(1, Verdict.Pass), (2, Verdict.Fail)]",
        ),
        "the drill probe `case` must be declared `-> Verdict`, not `-> str`",
    );
}

#[test]
fn drill_param_missing_wording() {
    assert_broken(
        "always",
        &drill_rig("", "Verdict", "[(1, Verdict.Pass), (2, Verdict.Fail)]"),
        "the drill probe `case` needs a parameter named `param` for each case's input",
    );
}

#[test]
fn store_types_conflict_wording() {
    assert_broken(
        "hourly",
        "def due(ctx: Context[str]) -> bool:\n    return True\n\ndef probe(ctx: Context[int]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n",
        "functions of this rig declare different store types: Context[int] and Context[str]; use one",
    );
    // The drill probe comes last: after a cue, and after a probe.
    assert_broken(
        "hourly",
        "def due(ctx: Context[str]) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context[int], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[str] and Context[int]; use one",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context[int]) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context[bool], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[int] and Context[bool]; use one",
    );
}

#[test]
fn drill_case_wording() {
    for (cases, why) in [
        (
            "((1, Verdict.Pass), (2, Verdict.Fail))",
            "drill_probe cases must be a list of (input, expected) pairs",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Fail, 3)]",
            "drill case 2 must be an (input, expected) pair, not `(2, Verdict.Fail, 3)`",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Error)]",
            "drill case 2: expected must be Verdict.Pass, Verdict.Fail or Verdict.Unknown, not `Verdict.Error`",
        ),
        (
            "[(\"a\", Verdict.Pass), (2, Verdict.Fail)]",
            "drill case 1: input `\"a\"` doesn't match param's type int",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Unknown)]",
            "drill cases need at least one case expecting Verdict.Pass and one expecting Verdict.Fail, so the rig is shown to be able to fail",
        ),
    ] {
        assert_broken("always", &drill_rig(", param: int", "Verdict", cases), why);
    }
}

#[test]
fn drill_probe_call_always_checked() {
    // Cases of None: the drill gate isn't skipped.
    assert_broken(
        "always",
        &drill_rig(", param: int", "Verdict", "None"),
        "drill_probe cases must be a list of (input, expected) pairs",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(None, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
        "the drill probe `None` is not a function defined with def",
    );
    // Neither is locked.
    for rig in [
        drill_rig(", param: int", "Verdict", "None"),
        format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(None, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
    ] {
        let dir = unlocked("always", &rig);
        let (code, out) = lock(dir.path(), &["x"]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("✗ not locked: x — BROKEN: "), "{out}");
    }
}

// ---- loading ----

#[test]
fn rig_star_missing_or_ignored_wording() {
    let dir = unlocked("always", common::PASSING_RIG);
    let p = dir.path();
    std::fs::remove_file(p.join(".oughta/rigs/x/rig.star")).unwrap();
    write(p, ".oughta/rigs/x/lib.star", "H = 1\n");
    let text = status_text(p);
    assert!(
        text.contains("  .oughta/rigs/x/rig.star is missing\n"),
        "{text}"
    );
    write(p, ".oughta/rigs/x/rig.star", common::PASSING_RIG);
    write(p, ".gitignore", "rig.star\n");
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(
            "  .oughta/rigs/x/rig.star is matched by a .gitignore, so it can't be hashed\n"
        ),
        "{text}"
    );
}

#[test]
fn load_rig_name_wording() {
    for name in ["t", "nope"] {
        assert_broken(
            "always",
            &format!(
                "load(\"rig:{name}\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            &format!(
                ".oughta/rigs/x/rig.star:1: load(\"rig:{name}\"): `{name}` is not a concrete ought in the spec"
            ),
        );
    }
}

#[test]
fn load_path_dot_prefix() {
    // lib.star prints once: both paths name the same file, loaded once.
    let dir = unlocked(
        "always",
        "load(\"./lib.star\", \"H\")\nload(\"lib.star\", \"K\")\nload(\"shared:./s.star\", \"S\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(\"%d %d %d\" % (H, K, S))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib.star",
        "print(\"lib loaded\")\nH = 1\nK = 2\n",
    );
    write(p, ".oughta/shared/s.star", "S = 3\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    let r = row(p, &[], &[]);
    assert_eq!(r["reason"], "1 2 3", "{r}");
    assert_eq!(r["output"], "lib loaded\n", "{r}");
}

// ---- Context at runtime ----

#[test]
fn store_shared_within_reading() {
    let rig = "def due(ctx: Context[str]) -> bool:\n    ctx.write_store(\"from the cue\")\n    return True\n\ndef probe(ctx: Context[str]) -> Verdict:\n    seen = ctx.read_store()\n    ctx.write_store(\"from the probe\")\n    return Verdict.Fail(\"%s, then %s\" % (seen, ctx.read_store()))\n\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n";
    let dir = setup("hourly", rig);
    let p = dir.path();
    assert_eq!(
        verdict(p, &[]),
        ("FAIL".into(), "from the cue, then from the probe".into())
    );
    assert!(read(p, ".oughta/rigs/x/state/store.json").contains("\"from the probe\""));
}

#[test]
fn empty_env_var_passed() {
    let dir = setup(
        "always",
        &probe_rig(
            ", OUGHTA_A: str, OUGHTA_B: str = \"default\"",
            "    return Verdict.Fail(\"[%s] [%s]\" % (OUGHTA_A, OUGHTA_B))",
        ),
    );
    let p = dir.path();
    assert_eq!(
        verdict(p, &[("OUGHTA_A", ""), ("OUGHTA_B", "")]),
        ("FAIL".into(), "[] []".into())
    );
}

#[test]
fn command_output_stays_in_rig() {
    let echo = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo OUGHTA_MARKER_7\"]"
    } else {
        "[\"echo\", \"OUGHTA_MARKER_7\"]"
    };
    let dir = setup(
        "always",
        &probe_rig(
            "",
            &format!(
                "    r = ctx.run_command({echo})\n    return Verdict.Fail(\"seen %s\" % (\"OUGHTA_MARKER_7\" in r.value.standard_output))"
            ),
        ),
    );
    let p = dir.path();
    let r = row(p, &[], &[]);
    assert_eq!(
        (&r["reason"], &r["output"]),
        (&"seen True".into(), &"".into())
    );
    for file in ["last.json", "last.output", "history.jsonl"] {
        let text = read(p, &format!(".oughta/rigs/x/state/{file}"));
        assert!(!text.contains("OUGHTA_MARKER_7"), "{file}: {text}");
    }
}

#[test]
fn read_file_text_unchanged() {
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    t = ctx.read_file(\"data.txt\").value\n    return Verdict.Fail(\"%d %s\" % (len(t), t.endswith(\"\\r\\n\")))",
        ),
    );
    let p = dir.path();
    std::fs::write(p.join("data.txt"), b"\xef\xbb\xbfa\r\nb\r\n").unwrap();
    // The byte order mark is one character; both CRLFs are kept.
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "7 True".into()));
}

#[test]
fn verdict_kind_comparison_at_runtime() {
    for op in ["==", "!="] {
        assert_error(
            &probe_rig(
                "",
                &format!(
                    "    if any_of(Verdict.Fail(\"x\")) {op} any_of(Verdict.Fail):\n        return Verdict.Pass\n    return Verdict.Fail(\"compared\")"
                ),
            ),
            "can't compare a Verdict with a kind using ==: compare its kind instead, as in `v.kind == Verdict.Fail`",
        );
    }
}

#[test]
fn more_values_print_readably() {
    let body = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\" | \".join([str(ctx.previous_reading), str(ok.value), str(missing.error), str(ctx.run_command), str(Verdict), str(Rig), str(Context)]))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    verdict(p, &[]);
    assert_eq!(
        verdict(p, &[]).1,
        "PreviousReading(…) | CommandOutput(…) | CommandError(…) | ctx.run_command | Verdict | Rig | Context"
    );
}

// ---- run's output ----

#[test]
fn read_detail_order() {
    let rig = format!(
        "def due(ctx: Context) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/rig.star", &format!("{rig}# changed\n"));
    let out = oughta(p)
        .args(["run", "x", "--drift", "MODIFIED", "-v"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.lines().next().unwrap();
    let detail = line.strip_prefix("✓ PASS     x  ").expect(line);
    let parts: Vec<&str> = detail.split(" · ").collect();
    assert_eq!(parts.len(), 3, "{line}");
    let time = parts[0].strip_suffix('s').unwrap();
    assert!(time.split_once('.').is_some_and(|(a, b)| {
        a.parse::<u64>().is_ok() && b.len() == 1 && b.parse::<u8>().is_ok()
    }));
    let cue = parts[1]
        .strip_prefix("cue ")
        .and_then(|c| c.strip_suffix("ms"))
        .expect(line);
    assert!(cue.parse::<u64>().is_ok(), "{line}");
    assert_eq!(parts[2], "drift MODIFIED", "{line}");
}

#[test]
fn slow_cue_reason_says_the_fix() {
    let rig = format!(
        "def due(ctx: Context) -> bool:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "ERROR".into(),
            "E0420: the cue for x took over 1s. Cues must be very fast; move slow work into the probe"
                .into()
        )
    );
    let out = oughta(dir.path()).args(["run", "x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "an ERROR reading exits 1");
}
