use crate::common;
use crate::helpers::run_behaviors::*;
use common::{lock, oughta, write};

const RUN_IT: &str = "ctx.run_command([\"sh\", \"test-x.sh\"])";

#[test]
fn outside_tests_only_from_probes() {
    let cue = format!(
        "def cue(ctx: CueContext) -> bool:\n    {RUN_IT}\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    );
    let drilled = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    {RUN_IT}\n    if param == 2:\n        return Verdict.Fail(\"two\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
    );
    // A shared fixture's test files count for each probe that uses it, unless inside that rig's
    // folder; its test runners and files in .oughta/shared/ don't.
    let fixture = format!(
        "def create_suite(ctx: SharedFixtureContext) -> dict[str, typing.Any]:\n    {RUN_IT}\n    ctx.run_command([\"pytest\", \"-q\"])\n    ctx.run_command([\"sh\", \".oughta/rigs/fixture/test-own.sh\"])\n    ctx.run_command([\"sh\", \".oughta/shared/test-shared.sh\"])\n    return {{}}\n\nSUITE = SharedFixture(create_suite, timeout_in_ms = 30000)\n"
    );
    let uses_fixture = "load(\"shared:suite.star\", \"SUITE\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    found = ctx.use_shared_fixture(SUITE)\n    if not found.is_ok:\n        return Verdict.Unknown(found.error.message)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n";
    let other_runs_it = RUN_IT.replacen("ctx.", "other.", 1);
    let in_copy = format!(
        "def probe(ctx: ProbeContext, OUGHTA_COPY: str) -> Verdict:\n    other = ctx.create_context_for_rig(\"helper\", OUGHTA_COPY)\n    {other_runs_it}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    );
    let at_root = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    other = ctx.create_context_for_rig(\"helper\")\n    {other_runs_it}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    );
    let dir = project(
        &spec(
            &[
                ("cue", "when asked"),
                ("drilled", "always"),
                ("fixture", "always"),
                ("other_user", "always"),
                ("in_copy", "always"),
                ("at_root", "always"),
                ("helper", "always"),
            ],
            "",
        ),
        &[
            ("cue", &cue),
            ("drilled", &drilled),
            ("fixture", uses_fixture),
            ("other_user", uses_fixture),
            ("in_copy", &in_copy),
            ("at_root", &at_root),
            ("helper", common::PASSING_RIG),
        ],
    );
    let p = dir.path();
    write(p, ".oughta/shared/suite.star", &fixture);
    write(p, "test-x.sh", "exit 0\n");
    write(p, ".oughta/rigs/fixture/test-own.sh", "exit 0\n");
    write(p, ".oughta/shared/test-shared.sh", "exit 0\n");
    let copy = tempfile::tempdir().unwrap();
    write(copy.path(), "test-x.sh", "exit 0\n");
    let copy_path = canonical(copy.path());

    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("note: "), "{out}");
    let run = |args: &[&str]| {
        let out = oughta(p)
            .args(args)
            .env("OUGHTA_COPY", &copy_path)
            .output()
            .unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let (code, out) = run(&["run"]);
    assert_eq!(code, 0, "{out}");
    // Only the probe that runs it at the project root, through a context it created, and the
    // probes that use the fixture.
    assert_eq!(out.matches("note: ").count(), 3, "{out}");
    let note =
        |tests: &str| format!("note: the probe ran tests outside the rig folder ({tests}), which");
    for (name, tests) in [
        ("at_root", "`test-x.sh`"),
        ("fixture", "`test-x.sh`"),
        (
            "other_user",
            "`test-x.sh`, `.oughta/rigs/fixture/test-own.sh`",
        ),
    ] {
        let (_, after) = line_of(&out, "✓", "PASS", name);
        assert!(after[0].trim().starts_with(&note(tests)), "{name}: {out}");
    }
    let (code, out) = run(&["drill", "drilled"]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("note: "), "{out}");
}
