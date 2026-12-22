# Cookbook: an ought over Rust code

The check is a set of Rust tests that compile against the subject crate's public API. They live in the rig folder, inside the hashing boundary; one test target of the crate compiles every rig's tests in one build, which runs once per `oughta run`, and each rig decides on its own tests in Starlark.

Runnable project: `examples/cookbook/rust_code/`.

```text
cd examples/cookbook/rust_code
oughta drill
oughta run refund_window --skip-cue -v
```

## The spec

```yaml
# oughts/billing.yaml
intent: Customers are charged and refunded correctly.

refund_window:
  intent: Orders can be refunded within 30 days of delivery, and not after.
  checked: whenever a file in src/ changes
```

## The tests

`.oughta/rigs/refund_window/test.rs`:

```text
use refunds::refund_allowed;

#[test]
fn delivery_day_can_be_refunded() {
    assert!(refund_allowed(0));
}

#[test]
fn day_30_can_be_refunded() {
    assert!(refund_allowed(30));
}

#[test]
fn day_31_is_refused() {
    assert!(!refund_allowed(31));
}
```

`tests/rigs.rs` wires each rig's `test.rs` into one test target, `rigs`, as a module named after the rig:

```text
// The tests that decide oughts' verdicts live in their rig folders, inside the hashing boundary.
// This file only wires each one in as a module of one test target: a rig whose line is missing
// runs no test, and fails.
#[path = "../.oughta/rigs/refund_window/test.rs"]
mod refund_window;
```

For the red step, add a stub of the API first: a stub that compiles and does the wrong thing, such as `pub fn refund_allowed(days_since_delivery: u32) -> bool { false }`, so the red run fails on the assertions, not on compiling: `failing: day_30_can_be_refunded, delivery_day_can_be_refunded`.

## Running the test target once

With several rigs, each running `cargo test` would be one test run per rig. A `SharedFixture` in `.oughta/shared/` runs the test target once per run and records each test's outcome, and each rig judges its own tests from that one run (`oughta help contract`):

```python
# .oughta/shared/rig_tests.star
# RIG_TESTS: one `cargo test --test rigs` per `oughta run`, for every rig. It records each test's
# outcome by its full name ("refund_window::day_30_can_be_refunded": "ok" or "FAILED"), the exit
# code and the output; each rig judges its own tests from it.

def run_rig_tests(ctx: SharedFixtureContext) -> dict[str, typing.Any]:
    result = ctx.run_command(["cargo", "test", "--test", "rigs"])
    if not result.is_ok:
        fail(result.error.message)
    output = result.value.standard_output + result.value.standard_error
    outcomes = {}
    for line in output.splitlines():
        if line.startswith("test ") and " ... " in line:
            name, _, outcome = line[len("test "):].partition(" ... ")
            outcomes[name] = outcome
    return {"exit_code": result.value.exit_code, "outcomes": outcomes, "output": output}

RIG_TESTS = SharedFixture(run_rig_tests, timeout_in_ms = 300000)
```

`oughta` runs `run_rig_tests` when a probe first asks for `RIG_TESTS`, and every probe of that run gets the same value. A failing test of another rig doesn't fail this one: `judge` reads only its own tests' outcomes, and fails when one of them didn't run. Editing `rig_tests.star` makes every rig `MODIFIED`.

## The rig

```python
# .oughta/rigs/refund_window/rig.star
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
```

## A checker crate for rig-only dependencies

A check that needs a crate the subject doesn't, such as `syn` to check the syntax tree ("no file in src/ calls `.unwrap()`", which a text search gets wrong for a call split over lines or one in a comment), gets a crate of its own under `.oughta/shared/`, so the dependency stays out of the subject's `Cargo.toml`.

`.oughta/shared/checker/Cargo.toml`:

```text
[package]
name = "checker"
version = "0.1.0"
edition = "2021"
publish = false

# A workspace of its own, apart from the subject's.
[workspace]

[dependencies]
syn = { version = "2", features = ["full", "visit"] }

# The self-tests of the rig no_unwrap_in_src, in its folder.
[[test]]
name = "no_unwrap_in_src"
path = "../../rigs/no_unwrap_in_src/test.rs"
```

`.oughta/shared/checker/src/lib.rs`:

```text
//! Checks over the syntax tree of Rust source, for the rigs.

use syn::visit::Visit;

/// How many `.unwrap()` calls `source` makes, or why it doesn't parse.
pub fn unwrap_calls(source: &str) -> Result<usize, String> {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut calls = UnwrapCalls(0);
    calls.visit_file(&file);
    Ok(calls.0)
}

struct UnwrapCalls(usize);

impl<'a> Visit<'a> for UnwrapCalls {
    fn visit_expr_method_call(&mut self, call: &'a syn::ExprMethodCall) {
        if call.method == "unwrap" {
            self.0 += 1;
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}
```

`.oughta/shared/checker/src/main.rs` reads each file named on its command line, prints each one with calls or that doesn't parse, and exits 1 if any. Run `cargo generate-lockfile --manifest-path .oughta/shared/checker/Cargo.toml` once and commit `.oughta/shared/checker/Cargo.lock`: with `--locked`, the dependencies change only with that lockfile, inside the boundary, which shows as drift. `--target-dir` keeps the build out of `.oughta/shared/`:

```python
CHECKER = ["--manifest-path", ".oughta/shared/checker/Cargo.toml", "--locked", "--target-dir", "target/checker"]
SELF_TESTS = ["cargo", "test", "-q"] + CHECKER + ["--test", "no_unwrap_in_src"]
CHECK = ["cargo", "run", "-q"] + CHECKER + ["--"]       # then the files `git ls-files src` lists
```

Drilling a Rust rig runs only the Starlark judge, on sample `cargo` output, never the Rust checker: a checker that stopped finding anything still drills clean. Give it self-tests that feed it known-bad source and expect a finding, in the rig's `test.rs`, and have the probe run them before the check; when they fail, the checker is wrong, not the subject, and the probe calls `fail()`, which makes the reading `ERROR`.

`.oughta/rigs/no_unwrap_in_src/test.rs`:

```text
use checker::unwrap_calls;

#[test]
fn finds_a_call_split_over_lines() {
    assert_eq!(unwrap_calls("fn f() { x\n    .unwrap(); }"), Ok(1));
}

#[test]
fn ignores_comments_and_strings() {
    assert_eq!(unwrap_calls("// x.unwrap()\nfn f() { let s = \".unwrap()\"; }"), Ok(0));
}
```

The checker is in `.oughta/shared/` so several rigs can use it: editing it makes every rig `MODIFIED`.

## Notes

- Each rig's tests are in its folder, so editing them makes only that ought `MODIFIED`. Adding a rig adds a line to `tests/rigs.rs`, which is outside the boundary: a missing or wrong line means the named tests don't run, and the rig fails.
- All rigs' tests share one build and one `target/`. Helpers they share go in `.oughta/shared/` (wired in the same way); editing them makes every rig `MODIFIED`.
- `cargo fmt` follows `#[path]` into the rigs' `test.rs` files and can change them, which is drift: format before `oughta lock`.
- Only the public API is reachable from `tests/`. A test of private items is `.oughta/rigs/NAME/unit.rs`, declared in the module it tests: `#[cfg(test)] #[path = "../.oughta/rigs/NAME/unit.rs"] mod NAME;`.
- Dependencies come from the crate's own `Cargo.lock`, outside the boundary: pin what matters (`oughta help cookbook/pinning`).
- A check that needs no compiling and no syntax tree, such as "every file in src/ starts with a `//!` comment", reads the files with `ctx.read_file` instead: see `oughta help rig`.
