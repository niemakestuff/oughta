# Shared probe logic for oughts shown by native tests: run `cargo test` with some filters and
# judge its exit code and output. Running zero tests is a failure, and with `--exact` every named
# test must pass, so a missing or renamed native test never passes silently. A test that returns
# early because this machine lacks what it needs prints a line ending in "; skipped": it checked
# nothing, so the verdict is Unknown, not Pass.
#
# A test that decides a rig's verdict lives in that rig's folder, inside the hashing boundary:
# `test.rs`, wired into the `rigs` test target by tests/rigs.rs, or `unit.rs`, declared as a module
# of the src/ module whose private items it tests. `run_rig_tests` runs exactly those.

# `expected`: how many tests the filters name exactly (0 when they're prefixes). `host`: the target
# rustc builds for here (its `host:` line). `only_on`: for an ought about some systems only,
# "windows", "unix" or "linux"; "" for every system.
TestRun = record(exit_code = int, output = str, expected = field(int, 0), host = field(str, ""), only_on = field(str, ""))

SKIPPED = "; skipped"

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

def applies_here(host: str, only_on: str) -> bool:
    """Whether a claim about the systems `only_on` names applies on `host`, a target triple. With
    no host known, it does: the tests run."""
    if only_on == "" or host == "":
        return True
    windows = "-windows" in host
    if only_on == "windows":
        return windows
    if only_on == "unix":
        return not windows
    if only_on == "linux":
        return "-linux" in host
    fail("only_on must be \"windows\", \"unix\" or \"linux\", not %r" % only_on)

def skips(output: str) -> list[str]:
    """Each line ending in "; skipped" that a passing test printed, after its name."""
    found = []
    name = ""
    for line in output.splitlines():
        line = line.strip()
        # `--show-output` puts each passing test's output under "---- NAME stdout ----".
        if line.startswith("---- ") and line.endswith(" stdout ----"):
            name = line[len("---- "):len(line) - len(" stdout ----")]
        elif line.endswith(SKIPPED):
            found.append("%s: %s" % (name, line) if name != "" else line)
    return found

def judge_tests(run: TestRun) -> Verdict:
    # The ought claims something only about other systems: here it holds with nothing to check.
    if not applies_here(run.host, run.only_on):
        return Verdict.Pass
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
    skipped = skips(run.output)
    if len(skipped) > 0:
        return Verdict.Unknown("a native test checked nothing on this machine:\n" + "\n".join(skipped))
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

def cargo_arguments(arguments: list[str]) -> list[str]:
    """The command for `cargo test` with `arguments`, showing what passing tests printed."""
    shown = ["--show-output"] if "--" in arguments else ["--", "--show-output"]
    return ["cargo", "test", "-q"] + arguments + shown

def host_of(ctx: Context) -> str | None:
    """The target rustc builds for here, such as x86_64-pc-windows-msvc, or None."""
    result = ctx.run_command(["rustc", "-vV"])
    if not result.is_ok or result.value.exit_code != 0:
        return None
    for line in result.value.standard_output.splitlines():
        if line.startswith("host: "):
            return line[len("host: "):].strip()
    return None

def run_tests(ctx: Context, arguments: list[str], only_on: str = "") -> Verdict:
    """Runs `cargo test -q ARGUMENTS` and judges it. With `only_on`, for an ought about some
    systems only ("windows", "unix" or "linux"), it passes on the others without running a test."""
    host = ""
    if only_on != "":
        found = host_of(ctx)
        if found == None:
            return Verdict.Unknown("could not tell this system from rustc -vV")
        host = found
        if not applies_here(host, only_on):
            return judge_tests(TestRun(exit_code = 0, output = "", host = host, only_on = only_on))
    result = ctx.run_command(cargo_arguments(arguments))
    if not result.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % result.error.message)
    out = result.value
    return judge_tests(TestRun(exit_code = out.exit_code, output = out.standard_output + "\n" + out.standard_error, expected = expected_tests(arguments), host = host, only_on = only_on))

def rig_test_arguments(rig: str, tests: list[str], unit_tests: list[str], unit_module: str) -> list[str]:
    """The `cargo test` arguments that run exactly the named tests of the rig folder of `rig`:
    `tests` from its test.rs (`RIG::TEST` in the `rigs` target) and `unit_tests` from its unit.rs,
    a module of the src/ module `unit_module` (`MODULE::RIG::TEST` in the binary; `RIG::TEST` for
    "main", the crate root)."""
    if len(tests) == 0 and len(unit_tests) == 0:
        fail("name at least one test")
    if len(unit_tests) > 0 and unit_module == "":
        fail("unit_tests need the unit_module that declares the rig's unit.rs")
    targets = []
    names = []
    if len(tests) > 0:
        targets += ["--test", "rigs"]
        names += ["%s::%s" % (rig, name) for name in tests]
    if len(unit_tests) > 0:
        targets += ["--bin", "oughta"]
        module = "" if unit_module == "main" else unit_module + "::"
        names += ["%s%s::%s" % (module, rig, name) for name in unit_tests]
    return targets + ["--", "--exact"] + names

def run_rig_tests(ctx: Context, tests: list[str] = [], unit_tests: list[str] = [], unit_module: str = "", only_on: str = "") -> Verdict:
    """Runs the named native tests that live in this rig's folder (see `rig_test_arguments`) and
    judges them as `run_tests` does: every one must run and pass."""
    return run_tests(ctx, rig_test_arguments(ctx.ought_name, tests, unit_tests, unit_module), only_on = only_on)

def drill_tests(param: TestRun) -> Verdict:
    return judge_tests(param)

# Drill cases for `drill_tests`: sample `cargo test -q` results.
TEST_RUN_CASES = [
    (TestRun(exit_code = 0, output = "\nrunning 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.52s\n\n"), Verdict.Pass),
    (TestRun(exit_code = 0, output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s\n\nrunning 2 tests\n..\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 1.20s\n"), Verdict.Pass),
    (TestRun(exit_code = 101, output = "running 1 test\nF\nfailures:\n\n---- g01 stdout ----\nassertion failed\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.40s\n\nerror: test failed, to rerun pass `--test run`\n"), Verdict.Fail),
    (TestRun(exit_code = 0, output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.00s\n"), Verdict.Fail),
    (TestRun(exit_code = 101, output = "error[E0425]: cannot find value `x` in this scope\nerror: could not compile `oughta` (test \"run\") due to 1 previous error\n"), Verdict.Fail),
    (TestRun(exit_code = 0, output = "\nrunning 1 test\n.\nsuccesses:\n\n---- links stdout ----\nsymlinks unavailable here; skipped\n\n\nsuccesses:\n    links\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.10s\n", expected = 1), Verdict.Unknown),
    (TestRun(exit_code = 0, output = "\nrunning 1 test\n.\nsuccesses:\n\n---- links stdout ----\nmade a symlink, not skipped\n\n\nsuccesses:\n    links\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.10s\n", expected = 1), Verdict.Pass),
    (TestRun(exit_code = 0, output = "", host = "x86_64-unknown-linux-gnu", only_on = "windows"), Verdict.Pass),
    (TestRun(exit_code = 0, output = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.00s\n", expected = 1, host = "x86_64-pc-windows-msvc", only_on = "windows"), Verdict.Fail),
]
