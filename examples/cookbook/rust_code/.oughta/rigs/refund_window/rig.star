# refund_window: the check is the Rust tests in test.rs next to this file, inside the hashing
# boundary. tests/rigs.rs compiles them as module refund_window of the crate's `rigs` test target,
# against its public API. RIG_TESTS runs that target once per run; this rig judges its own tests.

load("shared:rig_tests.star", "RIG_TESTS")

TESTS = ["day_30_can_be_refunded", "day_31_is_refused", "delivery_day_can_be_refunded"]
MODULE = "refund_window::"
WATCHED = ["src", "tests"]

# What the test run showed: each test's outcome by its full name, the exit code and the output.
Run = record(exit_code = int, outcomes = dict[str, str], output = str)

# The first error line, or the last line.
def summary(text: str) -> str:
    lines = text.strip().splitlines()
    for line in lines:
        if line.startswith("error"):
            return line
    if lines:
        return lines[-1]
    return "no output"

# The decision logic, shared by the probe and the drill probe. Other rigs' tests don't count.
def judge(run: Run) -> Verdict:
    failed = [name for name in TESTS if run.outcomes.get(MODULE + name) == "FAILED"]
    if failed:
        return Verdict.Fail("failing: " + ", ".join(failed))
    passed = [name for name in TESTS if run.outcomes.get(MODULE + name) == "ok"]
    if len(passed) == len(TESTS):
        return Verdict.Pass
    if run.outcomes:
        return Verdict.Fail("not all %d tests ran: one is missing from test.rs, or tests/rigs.rs doesn't wire it in" % len(TESTS))
    if "error: linker" in run.output or "error: linking with" in run.output:
        return Verdict.Unknown("no working linker: " + summary(run.output))
    if "could not compile" in run.output:
        return Verdict.Fail("the test doesn't compile against the crate: " + summary(run.output))
    return Verdict.Unknown("cargo exited %d without a test result: %s" % (run.exit_code, summary(run.output)))

# The cue: the store holds a snapshot of src/ and tests/ (last commit, uncommitted diff, untracked
# files and their contents). Before the first commit, `git log` and `git diff HEAD` fail, so it
# fires on every run.
def snapshot(ctx: Context[str]) -> str | None:
    commit = ctx.run_command(["git", "log", "-1", "--format=%H", "--"] + WATCHED)
    diff = ctx.run_command(["git", "diff", "HEAD", "--"] + WATCHED)
    new = ctx.run_command(["git", "ls-files", "-z", "--others", "--exclude-standard", "--"] + WATCHED)
    if not commit.is_ok or not diff.is_ok or not new.is_ok:
        return None
    if commit.value.exit_code != 0 or diff.value.exit_code != 0 or new.value.exit_code != 0:
        return None
    untracked = [path for path in new.value.standard_output.split("\0") if path != ""]
    contents = ""
    if untracked:
        hashed = ctx.run_command(["git", "hash-object", "--"] + untracked)
        if not hashed.is_ok or hashed.value.exit_code != 0:
            return None
        contents = hashed.value.standard_output
    return "%s %d %s %s" % (commit.value.standard_output.strip(), hash(diff.value.standard_output), new.value.standard_output, contents)

def changed(ctx: CueContext[str]) -> bool:
    now = snapshot(ctx)
    if now == None:
        return True                                  # can't tell: look
    before = ctx.read_store()
    ctx.write_store(now)                             # kept only on PASS, FAIL or SKIPPED
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True                                  # never checked, or not passing: keep looking
    return now != before

def probe(ctx: ProbeContext[str]) -> Verdict:
    run = ctx.use_shared_fixture(RIG_TESTS)
    if not run.is_ok:
        return Verdict.Unknown(run.error.message)
    found = run.value
    return judge(Run(exit_code = found["exit_code"], outcomes = found["outcomes"], output = found["output"]))

def drill_case(param: Run) -> Verdict:
    return judge(param)

ALL_OK = {MODULE + name: "ok" for name in TESTS}
ONE_FAILED = {MODULE + name: "FAILED" if name == "day_31_is_refused" else "ok" for name in TESTS}
ONE_MISSING = {MODULE + name: "ok" for name in TESTS[1:]}
OTHER_RIG_FAILED = {name: outcome for name, outcome in list(ALL_OK.items()) + [("other_rig::its_test", "FAILED")]}

NO_COMPILE = """error[E0425]: cannot find function `refund_allowed` in crate `refunds`
error: could not compile `refunds` (test "rigs") due to 1 previous error
"""

def main() -> Rig:
    return (
        Rig()
        .cue(changed)
        .probe(probe, timeout_in_ms = 300000)
        .drill_probe(drill_case, cases = [
            (Run(exit_code = 0, outcomes = ALL_OK, output = ""), Verdict.Pass),
            (Run(exit_code = 101, outcomes = OTHER_RIG_FAILED, output = ""), Verdict.Pass),
            (Run(exit_code = 101, outcomes = ONE_FAILED, output = ""), Verdict.Fail),
            (Run(exit_code = 0, outcomes = ONE_MISSING, output = ""), Verdict.Fail),
            (Run(exit_code = 101, outcomes = {}, output = NO_COMPILE), Verdict.Fail),
            (Run(exit_code = 101, outcomes = {}, output = "error: linker `link.exe` not found\n"), Verdict.Unknown),
            (Run(exit_code = 101, outcomes = {}, output = "error: failed to load manifest for package `refunds`\n"), Verdict.Unknown),
        ])
    )
