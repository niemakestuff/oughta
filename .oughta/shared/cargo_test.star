# Shared probe logic for oughts shown by native tests: run `cargo test` with some filters and
# judge its exit code and output. Running zero tests is a failure, and with `--exact` every named
# test must pass, so a missing or renamed native test never passes silently. A test that returns
# early because this machine lacks what it needs prints a line ending in "; skipped": it checked
# nothing, so the verdict is Unknown, not Pass.
#
# A test that decides a rig's verdict lives in that rig's folder, inside the hashing boundary:
# `test.rs`, wired into the `rigs` test target by tests/rigs.rs, or `unit.rs`, declared as a module
# of the src/ module whose private items it tests. `run_rig_tests` judges exactly those, from the
# outcomes of one `cargo test` of each target per run (NATIVE_TEST_OUTCOMES); `run_tests` runs a
# command of its own, for an ought about the tests themselves.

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

def rig_test_names(rig: str, tests: list[str], unit_tests: list[str], unit_module: str) -> list[list[str]]:
    """The tests `rig_test_arguments` names, each as [target, name]: "rigs" for the `rigs` test
    target, "oughta" for the binary's unit tests."""
    if len(tests) == 0 and len(unit_tests) == 0:
        fail("name at least one test")
    if len(unit_tests) > 0 and unit_module == "":
        fail("unit_tests need the unit_module that declares the rig's unit.rs")
    module = "" if unit_module == "main" else unit_module + "::"
    return [["rigs", "%s::%s" % (rig, name)] for name in tests] + [["oughta", "%s%s::%s" % (module, rig, name)] for name in unit_tests]

# The native test targets of this repository, by name: the binary's unit tests and the rigs' tests.
NATIVE_TEST_TARGETS = {"oughta": ["--bin", "oughta"], "rigs": ["--test", "rigs"]}

def native_test_command(arguments: list[str]) -> list[str]:
    """The command that runs every test of a target once, naming each test and showing what the
    passing ones printed, where a skip note appears."""
    return ["cargo", "test"] + arguments + ["--", "--show-output"]

def test_outcomes(exit_code: int, output: str) -> dict[str, typing.Any]:
    """What one `cargo test` of a target showed: its exit code, its last lines, and each test's
    outcome by name ("passed", "failed", "ignored" or "skipped") with its detail: the skip note
    of a test that printed a line ending in "; skipped", the last lines a failed test printed."""
    outcomes = {}
    printed = {}
    shown = ""
    for line in output.splitlines():
        text = line.strip()
        if text.startswith("test ") and " ... " in text:
            name, _, result = text[len("test "):].partition(" ... ")
            if result == "ok":
                outcomes[name] = "passed"
            elif result == "FAILED":
                outcomes[name] = "failed"
            elif result.startswith("ignored"):
                outcomes[name] = "ignored"
        elif text.startswith("---- ") and text.endswith(" stdout ----"):
            shown = text[len("---- "):len(text) - len(" stdout ----")]
            printed[shown] = []
        elif text in ["successes:", "failures:"]:
            shown = ""
        elif shown != "":
            printed[shown].append(text)
    tests = {}
    for name, outcome in outcomes.items():
        lines = printed.get(name, [])
        detail = ""
        skipped = [l for l in lines if l.endswith(SKIPPED)]
        if outcome == "passed" and len(skipped) > 0:
            outcome = "skipped"
            detail = skipped[0]
        elif outcome == "failed":
            detail = last_lines("\n".join(lines), 30)
        tests[name] = {"outcome": outcome, "detail": detail}
    return {"exit_code": exit_code, "tail": last_lines(output, 30), "tests": tests}

def run_native_tests(ctx: SharedFixtureContext) -> dict[str, typing.Any]:
    """Runs each native test target once and records its outcomes (`test_outcomes`)."""
    found = {}
    for target, arguments in NATIVE_TEST_TARGETS.items():
        result = ctx.run_command(native_test_command(arguments))
        if not result.is_ok:
            fail("could not run cargo: %s" % result.error.message)
        out = result.value
        # Over 1 MiB, the start is dropped, and with it the outcomes of the first tests.
        if out.standard_output.startswith("[oughta: "):
            fail("cargo test %s printed over 1 MiB, so some outcomes were dropped" % " ".join(arguments))
        found[target] = test_outcomes(out.exit_code, out.standard_output + "\n" + out.standard_error)
    return found

# The outcomes of every native test, by target: each target runs once per `oughta run`, when a rig
# first asks, and every rig reads its own tests' outcomes from it.
NATIVE_TEST_OUTCOMES = SharedFixture(run_native_tests, timeout_in_ms = 900000)

def judge_rig_tests(outcomes: dict[str, typing.Any], named: list[list[str]], host: str = "", only_on: str = "") -> Verdict:
    """Judges the named tests, each [target, name], from recorded outcomes: every one must have
    run and passed, and a skipped one checked nothing. With `only_on`, as `judge_tests`."""
    if not applies_here(host, only_on):
        return Verdict.Pass
    failed = []
    missing = []
    skipped = []
    for target, name in named:
        suite = outcomes.get(target)
        if suite == None:
            missing.append(name)
            continue
        test = suite["tests"].get(name)
        if test == None or test["outcome"] == "ignored":
            if len(suite["tests"]) == 0 and suite["exit_code"] != 0:
                return Verdict.Fail("cargo test exited %d before running a test:\n%s" % (suite["exit_code"], suite["tail"]))
            missing.append(name)
        elif test["outcome"] == "failed":
            failed.append("%s:\n%s" % (name, test["detail"]))
        elif test["outcome"] == "skipped":
            skipped.append("%s: %s" % (name, test["detail"]))
    if len(failed) > 0:
        return Verdict.Fail("%d of the %d named native tests failed:\n%s" % (len(failed), len(named), "\n".join(failed)))
    if len(missing) > 0:
        return Verdict.Fail("only %d of the %d named native tests ran: a named test is missing or renamed: %s" % (len(named) - len(missing), len(named), ", ".join(missing)))
    if len(skipped) > 0:
        return Verdict.Unknown("a native test checked nothing on this machine:\n" + "\n".join(skipped))
    return Verdict.Pass

def run_rig_tests(ctx: ProbeContext, tests: list[str] = [], unit_tests: list[str] = [], unit_module: str = "", only_on: str = "") -> Verdict:
    """Judges the named native tests that live in this rig's folder (see `rig_test_names`) from
    the run's one `cargo test` of each target (NATIVE_TEST_OUTCOMES): every one must have run and
    passed. With `only_on`, for an ought about some systems only ("windows", "unix" or "linux"),
    it passes on the others without asking for a test."""
    named = rig_test_names(ctx.ought_name, tests, unit_tests, unit_module)
    host = ""
    if only_on != "":
        found = host_of(ctx)
        if found == None:
            return Verdict.Unknown("could not tell this system from rustc -vV")
        host = found
        if not applies_here(host, only_on):
            return Verdict.Pass
    outcomes = ctx.use_shared_fixture(NATIVE_TEST_OUTCOMES)
    if not outcomes.is_ok:
        return Verdict.Unknown("could not run the native tests: %s" % outcomes.error.message)
    return judge_rig_tests(outcomes.value, named, host = host, only_on = only_on)

# A drill case for `drill_tests`: the outcomes a sample `cargo test` showed, the tests a rig names
# and where it runs.
TestOutcomes = record(outcomes = dict[str, typing.Any], named = list[list[str]], host = field(str, ""), only_on = field(str, ""))

def drill_tests(param: TestOutcomes) -> Verdict:
    return judge_rig_tests(param.outcomes, param.named, host = param.host, only_on = param.only_on)

PASSED_AND_FAILED = "\nrunning 3 tests\ntest a::passes ... ok\ntest a::fails ... FAILED\ntest a::skips ... ok\n\nsuccesses:\n\n---- a::skips stdout ----\nno console here; skipped\n\n\nsuccesses:\n    a::passes\n    a::skips\n\nfailures:\n\n---- a::fails stdout ----\nassertion failed\n\n\nfailures:\n    a::fails\n\ntest result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n"
SAMPLE_OUTCOMES = {"rigs": test_outcomes(101, PASSED_AND_FAILED), "oughta": test_outcomes(0, "\nrunning 1 test\ntest hash::a::works ... ok\n\nsuccesses:\n    hash::a::works\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n")}
NOT_BUILT = {"rigs": test_outcomes(101, "error[E0425]: cannot find value `x` in this scope\nerror: could not compile `oughta` (test \"rigs\") due to 1 previous error\n")}

# Drill cases for `drill_tests`: outcomes of sample `cargo test` runs.
TEST_RUN_CASES = [
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::passes"]]), Verdict.Pass),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::passes"], ["oughta", "hash::a::works"]]), Verdict.Pass),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::passes"], ["rigs", "a::fails"]]), Verdict.Fail),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::passes"], ["rigs", "a::renamed"]]), Verdict.Fail),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::skips"]]), Verdict.Unknown),
    (TestOutcomes(outcomes = NOT_BUILT, named = [["rigs", "a::passes"]]), Verdict.Fail),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::renamed"]], host = "x86_64-unknown-linux-gnu", only_on = "windows"), Verdict.Pass),
    (TestOutcomes(outcomes = SAMPLE_OUTCOMES, named = [["rigs", "a::renamed"]], host = "x86_64-pc-windows-msvc", only_on = "windows"), Verdict.Fail),
]
