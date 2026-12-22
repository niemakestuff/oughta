# api_unit_tests: wraps the native suite of services/api. The suite is part of the subject, not of
# this rig, so it isn't hashed. The rig judges the suite by its exit code, and adds the one thing an
# exit code can't show: that the suite has tests at all.

MANIFEST = "services/api/Cargo.toml"
SUITE = ["cargo", "test", "--manifest-path", MANIFEST]
LIST = ["cargo", "test", "--manifest-path", MANIFEST, "--", "--list"]

# What the probe saw: the suite's exit code and output, and the list of its tests.
Run = record(exit_code = int, output = str, listing = str)

# Test names in `cargo test -- --list` output: lines ending in ": test".
def count_tests(listing: str) -> int:
    count = 0
    for line in listing.splitlines():
        if line.endswith(": test"):
            count += 1
    return count

# The last `count` non-blank lines of `text`, where cargo names the failing tests.
def last_lines(text: str, count: int) -> str:
    lines = [line for line in text.splitlines() if line.strip() != ""]
    return "\n".join(lines[-count:])

# The decision logic, shared by the probe and the drill probe.
def judge(run: Run) -> Verdict:
    if run.exit_code != 0:
        return Verdict.Fail("exit code %d:\n%s" % (run.exit_code, last_lines(run.output, 20)))
    if count_tests(run.listing) == 0:
        return Verdict.Fail("services/api has no tests")
    return Verdict.Pass

def probe(ctx: ProbeContext) -> Verdict:
    suite = ctx.run_command(SUITE, timeout_in_ms = 500000)
    if not suite.is_ok:
        return Verdict.Unknown(suite.error.message)     # cargo missing, or the suite timed out
    listing = ""
    if suite.value.exit_code == 0:
        listed = ctx.run_command(LIST)
        if not listed.is_ok:
            return Verdict.Unknown(listed.error.message)
        listing = listed.value.standard_output
    output = suite.value.standard_output + "\n" + suite.value.standard_error
    return judge(Run(exit_code = suite.value.exit_code, output = output, listing = listing))

def drill_case(param: Run) -> Verdict:
    return judge(param)

TWO_TESTS = "tests::applies_discount: test\ntests::sums_prices: test\n\n2 tests, 0 benchmarks\n0 tests, 0 benchmarks\n"
NO_TESTS = "0 tests, 0 benchmarks\n0 tests, 0 benchmarks\n"
FAILED = "failures:\n    tests::applies_discount\n\ntest result: FAILED. 1 passed; 1 failed\n"

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 600000)
        .drill_probe(drill_case, cases = [
            (Run(exit_code = 0, output = "", listing = TWO_TESTS), Verdict.Pass),
            (Run(exit_code = 0, output = "", listing = NO_TESTS), Verdict.Fail),
            (Run(exit_code = 101, output = FAILED, listing = ""), Verdict.Fail),
        ])
    )
