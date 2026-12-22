# Cookbook: wrapping native tests

The project's own test suite (`cargo test`, `pytest`, `npm test`, `go test`) is part of the subject, not of the rig: the rig only runs it. `ctx.run_command_as_verdict` turns the exit code into a verdict (0 → `PASS`, non-zero → `FAIL` with the last lines of output, command missing or timed out → `UNKNOWN`). The rig adds what an exit code can't show: that the suite has tests at all. The drill cases feed sample results and listings.

Use this recipe only for an ought about the suite itself, like the one below. To check a behavior that a native test covers, check the behavior in the rig (`oughta help rig`), or move the test into the rig folder (below): a rig that passes because a test outside the boundary passes won't show drift when that test is weakened.

Runnable project: `examples/cookbook/native_tests/`.

```text
cd examples/cookbook/native_tests
oughta drill
oughta run -v
```

## The spec

```yaml
# oughts/behavior.yaml
intent: The app behaves as its users and the business expect.

api_unit_tests:
  intent: The native test suite in services/api has at least one test, and all its tests pass.
  checked: always
```

## The rig

```python
# .oughta/rigs/api_unit_tests/rig.star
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

def probe(ctx: ProbeContext) -> Verdict:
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
```

## Notes

- The smallest wrapper is `return ctx.run_command_as_verdict([...])` with no drill probe; `oughta drill` then runs the real suite under its 5-second limit, which most suites exceed. Give it a drill probe.
- `checked: always`: no cue; the suite runs on every `oughta run`. Use a cue (for example on `git diff`) if the suite is slow.
- The suite's files aren't hashed: editing tests doesn't make the ought drift. Pin the toolchain and dependencies the suite uses (`Cargo.lock`, `rust-toolchain.toml`) in the subject as usual.
- If the native test tool picks up `.oughta/`, add an ignore rule in that tool's config.

## A native test that checks a behavior

A test that decides an ought's verdict lives in that ought's rig folder, where it is hashed: editing it makes the ought `MODIFIED`. The subject's build compiles every rig's tests together, so there is one build and one `target/`. For a Rust crate (`oughta help cookbook/rust_code` has a runnable one):

- `.oughta/rigs/NAME/test.rs` holds the tests. `tests/rigs.rs` wires each rig folder in as a module of one test target, `#[path = "../.oughta/rigs/NAME/test.rs"] mod NAME;`, and the rig runs exactly its tests: `cargo test --test rigs -- --exact NAME::TEST ...`, each of which must run and pass.
- A test of private items is `.oughta/rigs/NAME/unit.rs`, declared in the module it tests: `#[cfg(test)] #[path = "../.oughta/rigs/NAME/unit.rs"] mod NAME;`.
- Helpers several rigs' tests use go in `.oughta/shared/`; a helper only one rig uses stays in its folder.
- The wiring lines are outside the boundary. That's safe: without its line, a rig's tests don't run, and the rig fails.
- With many such rigs, one `cargo test` per rig repeats the same work. A shared fixture in `.oughta/shared/` can run the test target once per run, with `--show-output`, and record each test's outcome; each rig then reads its own tests' outcomes from it with `ctx.use_shared_fixture` (`oughta help contract`). `oughta`'s own repository does this in `.oughta/shared/cargo_test.star`.
