# The rig contract

This contract is the whole interface between `oughta` and the rigs agents write.

## Rig layout and `main()`

- The rig folder is always `.oughta/rigs/<name>/`. It holds the rig's Starlark file, always named **`rig.star`**, plus any helpers and fixtures.
- **A rig declares its functions in `main()`**, which returns a `Rig` built step by step. Functions can have any names:

  ```python
  def judge_value(value: int) -> Verdict:            # shared decision logic
      if value <= 10:
          return Verdict.Pass
      return Verdict.Fail("value is %d, limit is 10" % value)

  def changed(ctx: Context) -> bool: ...
  def measure(ctx: Context, FOO_HOST: str) -> Verdict:
      return judge_value(int(ctx.run_command(["foo", "--host", FOO_HOST]).value.standard_output.strip()))
  def measure_case(ctx: Context, param: int) -> Verdict:
      return judge_value(param)

  def main() -> Rig:
      return (
          Rig()
          .cue(changed)
          .probe(measure, timeout_in_ms = 300000)
          .drill_probe(measure_case, cases = [
              (3,  Verdict.Pass),
              (42, Verdict.Fail),
          ])
      )
  ```

- **`main()`** takes no arguments and returns a `Rig`. Each method returns a new `Rig`. A multi-line chain is wrapped in parentheses (Starlark has no line continuation). `oughta` calls `main()` only on the rig it's running; loading a rig with `load()` just runs its top level, which only defines things.
- **`.probe(fn, timeout_in_ms = 60000)`** is required. `timeout_in_ms` is optional: how long the probe may run, in milliseconds (positive integer).
- **`.cue(fn)`** is required **if and only if** the ought's `when` isn't `always`. Cues have a fixed 1-second timeout. A cue only answers "should we look now?" and must be very fast: a `git diff`, a date check, reading the rig's store. Slow work belongs in the probe.
- **`.drill_probe(fn, cases = [...])`** is optional. It declares what `oughta drill` runs instead of the real probe; without it, `oughta drill` falls back to the real probe. It's a parameterized test:
  - `fn` takes a parameter named `param` (plus `ctx` and any UPPERCASE environment variables) and returns a `Verdict`. `oughta drill` calls it once per case, passing the case's input as `param`.
  - `cases` is a list of `(input, expected)` pairs. `input` is any value matching `param`'s declared type: a plain value, or a `record` for structured input (`DataSchema = record(a = int, b = int)`). `expected` is a verdict kind (`Verdict.Pass`, `Verdict.Fail`, `Verdict.Unknown`), compared by kind only.
  - At least one case must expect `Pass` and at least one must expect `Fail`.
  - Every case input is checked against `param`'s declared type when the rig is loaded.
  - Drills have a fixed 5-second timeout per ought.
  - Missing `param`, fewer than the required cases, or a mistyped case makes the ought `BROKEN`.
- **Rules:** each method at most once. A missing `main()`, a repeated method, or a missing or disallowed part makes the ought `BROKEN`, with the error and its location. `main()` is covered by `rig_hash` like the rest of the rig, so changing a timeout makes the ought `MODIFIED` until re-locked.

## Execution

- **Rigs run in the Starlark interpreter built into `oughta`**, the same way on Linux, macOS and Windows. A command the rig runs that isn't installed gives a `CommandError` (`NotFound`), never a silent skip. Rig files may use any line endings.
- **Commands run only through `ctx.run_command`**: working directory the project root, stdin closed, and a **minimal environment** plus the variables the function declared. The minimal environment is `PATH`, `HOME`, `LANG`/`LC_*`, `TMPDIR` and `OUGHTA_IS_RUNNING=<canonical project root>`, plus on Windows `SystemRoot`, `PATHEXT`, `TEMP`, `TMP`, `USERPROFILE` and `COMSPEC`. The first argument is resolved through `PATH` (and `PATHEXT` on Windows, so `npm` finds `npm.cmd`). Their output goes back to the rig, not into state.
- **`print()` output** from the rig is captured and stored with the reading. It's shown on `FAIL`/`ERROR` or with `-v`.
- **Output cap:** each stream of `run_command` (`standard_output`, `standard_error`) and the rig's `print()` output are capped at 1 MiB, keeping the **last** 1 MiB. Truncated text starts with a line `[oughta: N earlier bytes dropped]`.
- **Timeouts:** cues 1 second, fixed; probes `timeout_in_ms` from `.probe` (default 60000); drills 5 seconds per ought, fixed. A `run_command` call can set its own `timeout_in_ms`, within the time the function has left. When time runs out, every process the reading started is killed and the verdict is `ERROR (timeout)`. Pure Starlark code is stopped too.
- A reading must not modify `oughts/`, the lock, or the hashed files of `.oughta/rigs/`, `.oughta/shared/` and `.oughta/audits/`, nor its own `state/`. It persists only through the rig's store. Commands that need temporary files use the system's temp directory.

## Rig language: Starlark

- **Rigs are written in Starlark**, a small, deterministic, Python-like language built into `oughta`.
- **Types are required, always.** Every function in a rig must annotate all its arguments and its return type (`def check(value: int) -> Verdict:`). `oughta` runs Starlark's static typechecker on every rig before evaluating it, and types are also checked at runtime. A missing annotation or a type error makes the ought `BROKEN`, with the error and its location.
- **The dialect is standard Starlark plus type annotations:** no `while` loops, no recursion, no f-strings (use `%` or `.format()`), no `try`/`except`; `for` over finite values only.
- **Every rig must work on Linux, macOS and Windows.**

### Context

Everything that is part of `oughta`'s API reaches a rig through one `Context` object, passed to the rig's functions:

```python
ctx.ought_name                     # str: the ought this rig belongs to
ctx.current_time                   # Time: .date_iso, .hour_of_day, .day_of_week (int, 1 = Monday … 7 = Sunday), .unix_time_in_ms
ctx.previous_reading               # PreviousReading or None: .verdict_kind (VerdictKind), .read_at (Time), .last_passed_at (Time or None)
ctx.read_store()                   # T or None, with Context[T]
ctx.write_store(value)             # takes a T; kept only on PASS, FAIL or SKIPPED
ctx.run_command(arguments, timeout_in_ms = None)
                                   # Result: Ok(CommandOutput) or Err(CommandError)
ctx.run_command_as_verdict(arguments, timeout_in_ms = None)
                                   # Verdict
ctx.read_file(path)                # Result: Ok(str) or Err(CommandError); path relative to the project root
ctx.create_ctx_for_rig(name, subject_root = None)
                                   # Context for another rig, to call its loaded functions
```

- **`current_time`** is a snapshot taken when the run starts, so every rig in one run sees the same time. It's local time as the OS reports it (set `TZ` in a crontab if it matters).
- **`previous_reading`** is the ought's last reading. It's `None` if the ought has never been read, or if its last reading was taken under a different intent, when or rig than the current ones.
- **`run_command`** is the one universal capability. `arguments` is a list (never a shell string).
- **Errors are values, never exceptions.** `run_command` returns a `Result`: `.is_ok`, `.value`, `.error`. `Ok` holds a `CommandOutput` (`.exit_code`, `.standard_output`, `.standard_error`); a non-zero exit code is **not** an error. `Err` holds a `CommandError` (`.kind`: `"NotFound"`, `"CouldNotStart"` or `"TimedOut"`; `.message`). Reading `.value` of an `Err`, or `.error` of an `Ok`, gives `ERROR`.
- **`run_command_as_verdict`**: exit code 0 → `Verdict.Pass`; non-zero → `Verdict.Fail` with the exit code and the last lines of output as the reason; any `Err` (including `TimedOut`) → `Verdict.Unknown` with the error message.
- **Parsing output:** rigs get Starlark's built-in `json` module (`json.decode(...)`, `json.encode(...)`).
- **`read_file`** reads a text file relative to the project root (no `..`, no absolute paths) and returns a `Result` holding a `str`. A missing file gives `Err` with kind `"NotFound"`; any other read failure gives `"CouldNotStart"`. A path with `..` or an absolute path gives `ERROR`.
- **`create_ctx_for_rig`** returns a Context for another concrete ought with drift `OK`, to pass to functions loaded from its rig. With `subject_root` (an absolute path, normally a temporary copy), it runs commands and reads files there instead of the project root. Its store is read-only, nothing is recorded for that ought, and it runs within the caller's time. It's typed `Context[typing.Any]`.

### Environment variables

A rig function that `oughta` calls (cue, probe or drill probe) declares the environment variables it needs as typed parameters after `ctx`, and `oughta` passes exactly those, matched by name. They must be typed `str`. Optional ones have a default. A required variable that isn't set gives `ERROR` naming it. On Windows, names match case-insensitively. Calls made through `create_ctx_for_rig` get nothing injected.

```python
def measure(ctx: Context, FOO_HOST: str, FOO_PORT: str = "8080") -> Verdict: ...
```

| Parameter name | Receives |
|---|---|
| `ctx` | The `Context` |
| `param` | A drill case's input (drill probes only) |
| UPPERCASE (`FOO_HOST`) | The environment variable of that name |

Any other parameter name, or `param` on a cue or probe, makes the ought `BROKEN`.

### Store

Each rig can keep **one value between readings**, declared with a type parameter on `Context`:

```python
Store = record(last_commit = str, run_count = int)

def changed(ctx: Context[Store]) -> bool:
    store = ctx.read_store()                  # a Store, or None if nothing is stored yet
    ...
    ctx.write_store(Store(last_commit = head, run_count = 1))
```

- The store's type is any JSON-compatible type: a `record`, or a plain `str`, `int`, `bool`, `list[...]` or `dict[str, ...]`. A function that doesn't use the store just takes `Context`. All functions in one rig that use the store declare the same `T`.
- The whole value is read and written at once. No keys.
- Changing the rig starts fresh: under different hashes, with a value that no longer matches the declared type, or when unreadable, the store reads as `None`.
- Changes are kept only when the outcome is `PASS`, `FAIL` or `SKIPPED`. Drill probes see `read_store()` → `None` and `previous_reading` → `None`; their writes are discarded.

### Loading

- `load("lib/parse.star", "parse")` loads a helper file from the rig's own folder, always relative to the rig folder's root. `..` and absolute paths aren't allowed.
- `load("shared:git/diff.star", "changed_files")` loads a file from `.oughta/shared/`, with the same path rules. A plain relative `load()` inside a `shared/` file also starts from `.oughta/shared/`.
- `load("rig:only_a_to_b", "probe")` loads another ought's `rig.star` by the ought's name. Its top level runs; its `main()` isn't called. The loaded rig's folder becomes part of the loading rig's `rig_hash`. A name that isn't a concrete ought makes the loading ought `BROKEN`.
- A load loop makes the ought `BROKEN`.

## Results

**Cue** returns a `bool`: `True` runs the probe, `False` gives `SKIPPED`.

**Probe** returns a **`Verdict`**:

| Returned | Verdict |
|---|---|
| `Verdict.Pass` | `PASS` |
| `Verdict.Fail(reason)` | `FAIL` |
| `Verdict.Unknown(reason)` | `UNKNOWN`: couldn't tell (sensor offline, network down, tool missing) |

- **Reasons are required** for `Fail` and `Unknown`, and must not be empty.
- **`ERROR` can't be returned.** It comes only from a runtime error, Starlark's `fail()`, a timeout, or a value of the wrong type.
- **Verdict kinds.** Uncalled, `Verdict.Pass`, `Verdict.Fail`, `Verdict.Unknown` and `Verdict.Error` are kinds, used for comparisons and drill expectations. A returned `Verdict.Pass` behaves exactly like a called `Verdict`: it has `.kind` (`Verdict.Pass`) and `.reason` (`""`). Compare through `.kind` (`v.kind == Verdict.Fail`).

## Hashing boundary

> `oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. If your rig depends on anything outside them (packages, toolchains, system tools), pin it in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin. Unpinned dependencies are not protected: changes to them will not show as drift.
