# api_unit_tests: wraps the native suite of services/api. The suite is part of the subject, not of
# this rig, so it isn't hashed. run_command_as_verdict maps its exit code to a verdict; the rig adds
# the one thing that verdict can't show: that the suite has tests at all.

MANIFEST = "services/api/Cargo.toml"
SUITE = ["cargo", "test", "--manifest-path", MANIFEST]
LIST = ["cargo", "test", "--manifest-path", MANIFEST, "--", "--list"]

Run = record(suite = Verdict, listing = str)

# Test names in `cargo test -- --list` output: lines ending in ": test".
def count_tests(listing: str) -> int:
    count = 0
    for line in listing.splitlines():
        if line.endswith(": test"):
            count += 1
    return count

# The decision logic, shared by the probe and the drill probe.
def judge(run: Run) -> Verdict:
    if run.suite.kind != Verdict.Pass:
        return run.suite                    # Fail: exit code and last lines; Unknown: cargo missing or timed out
    if count_tests(run.listing) == 0:
        return Verdict.Fail("services/api has no tests")
    return Verdict.Pass

# PROGRAMDATA lets rustc find the MSVC linker on Windows; elsewhere it's unset and unused.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    suite = ctx.run_command_as_verdict(SUITE, timeout_in_ms = 500000)
    listing = ""
    if suite.kind == Verdict.Pass:
        listed = ctx.run_command(LIST)
        if not listed.is_ok:
            return Verdict.Unknown(listed.error.message)
        listing = listed.value.standard_output
    return judge(Run(suite = suite, listing = listing))

def drill_case(param: Run) -> Verdict:
    return judge(param)

TWO_TESTS = "tests::applies_discount: test\ntests::sums_prices: test\n\n2 tests, 0 benchmarks\n0 tests, 0 benchmarks\n"
NO_TESTS = "0 tests, 0 benchmarks\n0 tests, 0 benchmarks\n"

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 600000)
        .drill_probe(drill_case, cases = [
            (Run(suite = Verdict.Pass, listing = TWO_TESTS), Verdict.Pass),
            (Run(suite = Verdict.Pass, listing = NO_TESTS), Verdict.Fail),
            (Run(suite = Verdict.Fail("exit code 101: test result: FAILED. 1 passed; 1 failed"), listing = ""), Verdict.Fail),
            (Run(suite = Verdict.Unknown("cargo: not found"), listing = ""), Verdict.Unknown),
        ])
    )
