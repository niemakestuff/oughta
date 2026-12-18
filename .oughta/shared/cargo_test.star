# Shared probe logic for oughts shown by native tests: run `cargo test` with some filters and
# judge its exit code and output. Running zero tests is a failure, and with `--exact` every named
# test must pass, so a missing or renamed native test never passes silently.

# `expected`: how many tests the filters name exactly (0 when they're prefixes). `skipped`: the
# note a test prints when it returns early, as passed, because it can't check anything here.
TestRun = record(exit_code = int, output = str, expected = field(int, 0), skipped = field(str, ""))

def last_lines(text: str, count: int) -> str:
    lines = text.strip().splitlines()
    if len(lines) > count:
        lines = lines[len(lines) - count:]
    return "\n".join(lines)

def count_of(line: str, word: str) -> int:
    # "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; ..."
    total = 0
    for piece in line.replace(".", ";").split(";"):
        words = piece.strip().split(" ")
        if len(words) == 2 and words[1] == word and words[0].isdigit():
            total += int(words[0])
    return total

def judge_tests(run: TestRun) -> Verdict:
    passed = 0
    failed = 0
    for line in run.output.splitlines():
        line = line.strip()
        if line.startswith("test result:"):
            passed += count_of(line, "passed")
            failed += count_of(line, "failed")
    if run.exit_code != 0 or failed > 0:
        return Verdict.Fail("cargo test exited %d with %d failed:\n%s" % (run.exit_code, failed, last_lines(run.output, 30)))
    if passed == 0:
        return Verdict.Fail("no native test matched (none exists, or all are disabled on this platform), so nothing shows this ought")
    if passed < run.expected:
        return Verdict.Fail("only %d of the %d named native tests ran: a named test is missing or renamed:\n%s" % (passed, run.expected, last_lines(run.output, 30)))
    if run.skipped != "" and run.skipped in run.output:
        return Verdict.Unknown("a native test checked nothing on this system: %s" % run.skipped)
    return Verdict.Pass

# cargo options whose next argument is their value, not a test name.
CARGO_OPTIONS_WITH_VALUES = ["--test", "--manifest-path", "--package", "-p", "--bin", "--example", "--bench", "--target", "--target-dir", "--features", "-F", "--jobs", "-j", "--profile", "--color", "--message-format", "-Z"]

def expected_tests(arguments: list[str]) -> int:
    """With `--exact`, the number of test names among `arguments`; otherwise 0."""
    if "--exact" not in arguments:
        return 0
    names = 0
    skip_next = False
    for argument in arguments:
        if skip_next:
            skip_next = False
        elif argument in CARGO_OPTIONS_WITH_VALUES:
            skip_next = True
        elif not argument.startswith("-"):
            names += 1
    return names

def run_tests(ctx: Context, arguments: list[str], skipped: str = "") -> Verdict:
    """Runs `cargo test -q ARGUMENTS` and judges it. With `skipped`, the tests' output is shown
    (`--nocapture`), and a test that prints that note gives Unknown."""
    if skipped != "":
        arguments = arguments + ["--nocapture"]
    result = ctx.run_command(["cargo", "test", "-q"] + arguments)
    if not result.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % result.error.message)
    out = result.value
    return judge_tests(TestRun(exit_code = out.exit_code, output = out.standard_output + "\n" + out.standard_error, expected = expected_tests(arguments), skipped = skipped))

def drill_tests(param: TestRun) -> Verdict:
    return judge_tests(param)

# Drill cases for `drill_tests`: sample `cargo test -q` results.
TEST_RUN_CASES = [
    (TestRun(exit_code = 0, output = "\nrunning 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.52s\n\n"), Verdict.Pass),
    (TestRun(exit_code = 0, output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s\n\nrunning 2 tests\n..\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 1.20s\n"), Verdict.Pass),
    (TestRun(exit_code = 101, output = "running 1 test\nF\nfailures:\n\n---- g01 stdout ----\nassertion failed\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.40s\n\nerror: test failed, to rerun pass `--test run`\n"), Verdict.Fail),
    (TestRun(exit_code = 0, output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.00s\n"), Verdict.Fail),
    (TestRun(exit_code = 101, output = "error[E0425]: cannot find value `x` in this scope\nerror: could not compile `oughta` (test \"run\") due to 1 previous error\n"), Verdict.Fail),
    (TestRun(exit_code = 0, output = "\nrunning 1 test\nsymlinks unavailable here; skipped\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.10s\n", expected = 1, skipped = "symlinks unavailable here; skipped"), Verdict.Unknown),
    (TestRun(exit_code = 0, output = "\nrunning 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.10s\n", expected = 1, skipped = "symlinks unavailable here; skipped"), Verdict.Pass),
]
