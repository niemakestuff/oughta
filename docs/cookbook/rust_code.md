# Cookbook: an ought over Rust code

The check is a Rust test that compiles against the subject crate's public API. It lives in a small crate in `.oughta/shared/rust/`, inside the hashing boundary, with its own `Cargo.lock`; the rig runs it with `cargo test` and decides in Starlark.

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
  when: whenever a file in src/ changes
```

## The test crate

`.oughta/shared/rust/Cargo.toml` depends on the subject by path and is its own workspace; the subject's `Cargo.toml` has `[workspace] exclude = [".oughta"]`. `.oughta/shared/rust/.gitignore` holds `/target/`, so builds never change the rig's hash.

`.oughta/shared/rust/Cargo.toml`:

```text
# Tests that compile against the subject crate's public API, one file per ought.
[package]
name = "rigs"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
refunds = { path = "../../.." }

[workspace]
```

`.oughta/shared/rust/tests/refund_window.rs`:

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

## The rig

```python
# .oughta/rigs/refund_window/rig.star
# refund_window: the check is a Rust test in .oughta/shared/rust/tests/refund_window.rs,
# compiled against the subject crate's public API. Cargo.lock there pins its dependencies.

TEST = ["cargo", "test", "--manifest-path", ".oughta/shared/rust/Cargo.toml", "--test", "refund_window"]
WATCHED = ["src"]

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
    if run.exit_code == 0 and "test result: ok." in run.output:
        return Verdict.Pass
    failed = []
    for line in run.output.splitlines():
        if line.startswith("test ") and line.endswith(" ... FAILED"):
            failed.append(line[len("test "):-len(" ... FAILED")])
    if failed:
        return Verdict.Fail("failing: " + ", ".join(failed))
    if "error: linker" in run.output or "error: linking with" in run.output:
        return Verdict.Unknown("no working linker: " + summary(run.output))
    if "could not compile" in run.output:
        return Verdict.Fail("the test doesn't compile against the crate: " + summary(run.output))
    return Verdict.Unknown("cargo exited %d without a test result: %s" % (run.exit_code, summary(run.output)))

# The cue: the store holds a snapshot of src/ (last commit, uncommitted diff, untracked files).
def snapshot(ctx: Context[str]) -> str | None:
    commit = ctx.run_command(["git", "log", "-1", "--format=%H", "--"] + WATCHED)
    diff = ctx.run_command(["git", "diff", "HEAD", "--"] + WATCHED)
    new = ctx.run_command(["git", "ls-files", "--others", "--exclude-standard", "--"] + WATCHED)
    if not commit.is_ok or not diff.is_ok or not new.is_ok:
        return None
    if commit.value.exit_code != 0 or diff.value.exit_code != 0 or new.value.exit_code != 0:
        return None
    return "%s %d %s" % (commit.value.standard_output.strip(), hash(diff.value.standard_output), new.value.standard_output.strip())

def changed(ctx: Context[str]) -> bool:
    now = snapshot(ctx)
    if now == None:
        return True                                  # can't tell: look
    before = ctx.read_store()
    ctx.write_store(now)                             # kept only on PASS, FAIL or SKIPPED
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True                                  # never checked, or not passing: keep looking
    return now != before

# PROGRAMDATA lets rustc find the MSVC linker on Windows; elsewhere it's unset and unused.
def probe(ctx: Context[str], PROGRAMDATA: str = "") -> Verdict:
    result = ctx.run_command(TEST)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)
    out = result.value
    return judge(Run(exit_code = out.exit_code, output = out.standard_output + out.standard_error))

def drill_case(param: Run) -> Verdict:
    return judge(param)

PASSED = """running 3 tests
test day_30_can_be_refunded ... ok
test day_31_is_refused ... ok
test delivery_day_can_be_refunded ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
"""

ONE_FAILED = """running 3 tests
test day_30_can_be_refunded ... ok
test day_31_is_refused ... FAILED
test delivery_day_can_be_refunded ... ok

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `--test refund_window`
"""

NO_COMPILE = """error[E0425]: cannot find function `refund_allowed` in crate `refunds`
error: could not compile `rigs` (test "refund_window") due to 1 previous error
"""

def main() -> Rig:
    return (
        Rig()
        .cue(changed)
        .probe(probe, timeout_in_ms = 300000)
        .drill_probe(drill_case, cases = [
            (Run(exit_code = 0, output = PASSED), Verdict.Pass),
            (Run(exit_code = 101, output = ONE_FAILED), Verdict.Fail),
            (Run(exit_code = 101, output = NO_COMPILE), Verdict.Fail),
            (Run(exit_code = 101, output = "error: linker `link.exe` not found\n"), Verdict.Unknown),
            (Run(exit_code = 101, output = "error: failed to load manifest for dependency `refunds`\n"), Verdict.Unknown),
        ])
    )
```

## Notes

- One test file per ought in `.oughta/shared/rust/tests/`, run with `--test NAME`. All Rust rigs share one build. Only the public API is reachable.
- Editing anything in `.oughta/shared/` makes every rig `MODIFIED`.
- On Windows, rustc finds the MSVC linker through `PROGRAMDATA`, which isn't in the minimal environment: the probe declares `PROGRAMDATA: str = ""` to receive it. Without it, the build fails with ``linker `link.exe` not found``, which the rig reports as `UNKNOWN`.
- A check that needs no compiling, such as "no file in src/ calls `unwrap()`", reads the files with `ctx.read_file` instead: see `oughta help rig`.
