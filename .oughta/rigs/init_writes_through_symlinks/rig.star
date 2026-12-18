load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "TestRun", "expected_tests", "judge_tests")

# The test returns early, as passed, where it can't create a symlink (Windows without Developer
# Mode or administrator rights): run it with --nocapture to see its note, and say so.
SKIPPED = "symlinks unavailable here; skipped"
ARGUMENTS = ["--test", "init", "--", "--exact", "init_writes_through_a_symlinked_agents_md", "--nocapture"]

def judge(run: TestRun) -> Verdict:
    if SKIPPED in run.output and run.exit_code == 0:
        return Verdict.Unknown("this system can't create symlinks (on Windows: Developer Mode or administrator rights), so the test checked nothing")
    return judge_tests(run)

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    result = ctx.run_command(["cargo", "test", "-q"] + ARGUMENTS)
    if not result.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % result.error.message)
    out = result.value
    return judge(TestRun(exit_code = out.exit_code, output = out.standard_output + "\n" + out.standard_error, expected = expected_tests(ARGUMENTS)))

def drill(param: TestRun) -> Verdict:
    return judge(param)

SKIPPED_RUN = TestRun(exit_code = 0, output = "\nrunning 1 test\nsymlinks unavailable here; skipped\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.10s\n", expected = 1)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = TEST_RUN_CASES + [(SKIPPED_RUN, Verdict.Unknown)])
    )
