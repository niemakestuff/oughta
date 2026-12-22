# Cookbook: an ought over Rust code

The check is a set of Rust tests that compile against the subject crate's public API. They live in the rig folder, inside the hashing boundary; one test target of the crate compiles every rig's tests in one build, and the rig runs them with `cargo test` and decides in Starlark.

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

## The rig

```python
# .oughta/rigs/refund_window/rig.star
# refund_window: the check is the Rust tests in test.rs next to this file, inside the hashing
# boundary. tests/rigs.rs compiles them as module refund_window of the crate's `rigs` test target,
# against its public API; the rig runs each of them by name.

TESTS = ["delivery_day_can_be_refunded", "day_30_can_be_refunded", "day_31_is_refused"]
MODULE = "refund_window::"
COMMAND = ["cargo", "test", "--test", "rigs", "--", "--exact"] + [MODULE + name for name in TESTS]
WATCHED = ["src", "tests"]

Run = record(exit_code = int, output = str)

# The first error line, or the last line.
def summary(text: str) -> str:
    lines = text.strip().splitlines()
    for line in lines:
        if line.startswith("error"):
            return line
    if lines:
        return lines[-1]
    return "no output"

# The decision logic, shared by the probe and the drill probe.
def judge(run: Run) -> Verdict:
    if run.exit_code == 0 and ("test result: ok. %d passed;" % len(TESTS)) in run.output:
        return Verdict.Pass
    failed = []
    for line in run.output.splitlines():
        if line.startswith("test " + MODULE) and line.endswith(" ... FAILED"):
            failed.append(line[len("test " + MODULE):-len(" ... FAILED")])
    if failed:
        return Verdict.Fail("failing: " + ", ".join(failed))
    if run.exit_code == 0 and "test result: ok." in run.output:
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
    contents = ctx.run_command(["git", "hash-object", "--"] + untracked)
    if not contents.is_ok or contents.value.exit_code != 0:
        return None
    return "%s %d %s %s" % (commit.value.standard_output.strip(), hash(diff.value.standard_output), new.value.standard_output, contents.value.standard_output)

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
    result = ctx.run_command(COMMAND)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)
    out = result.value
    return judge(Run(exit_code = out.exit_code, output = out.standard_output + out.standard_error))

def drill_case(param: Run) -> Verdict:
    return judge(param)

PASSED = """running 3 tests
test refund_window::day_30_can_be_refunded ... ok
test refund_window::day_31_is_refused ... ok
test refund_window::delivery_day_can_be_refunded ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
"""

ONE_FAILED = """running 3 tests
test refund_window::day_30_can_be_refunded ... ok
test refund_window::day_31_is_refused ... FAILED
test refund_window::delivery_day_can_be_refunded ... ok

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `--test rigs`
"""

ONE_MISSING = """running 2 tests
test refund_window::day_31_is_refused ... ok
test refund_window::delivery_day_can_be_refunded ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
"""

NO_COMPILE = """error[E0425]: cannot find function `refund_allowed` in crate `refunds`
error: could not compile `refunds` (test "rigs") due to 1 previous error
"""

def main() -> Rig:
    return (
        Rig()
        .cue(changed)
        .probe(probe, timeout_in_ms = 300000)
        .drill_probe(drill_case, cases = [
            (Run(exit_code = 0, output = PASSED), Verdict.Pass),
            (Run(exit_code = 101, output = ONE_FAILED), Verdict.Fail),
            (Run(exit_code = 0, output = ONE_MISSING), Verdict.Fail),
            (Run(exit_code = 101, output = NO_COMPILE), Verdict.Fail),
            (Run(exit_code = 101, output = "error: linker `link.exe` not found\n"), Verdict.Unknown),
            (Run(exit_code = 101, output = "error: failed to load manifest for package `refunds`\n"), Verdict.Unknown),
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
- With several rigs, each running `cargo test` is one test run per rig. A `SharedFixture` in `.oughta/shared/` runs the test target once per run and records each test's outcome, and each rig judges its own tests from that one run (`oughta help contract`).
- Only the public API is reachable from `tests/`. A test of private items is `.oughta/rigs/NAME/unit.rs`, declared in the module it tests: `#[cfg(test)] #[path = "../.oughta/rigs/NAME/unit.rs"] mod NAME;`.
- Dependencies come from the crate's own `Cargo.lock`, outside the boundary: pin what matters (`oughta help cookbook/pinning`).
- A check that needs no compiling and no syntax tree, such as "every file in src/ starts with a `//!` comment", reads the files with `ctx.read_file` instead: see `oughta help rig`.
