# The rig contract

This contract is the whole interface between `oughta` and the rigs agents write.

## Rig layout and `main()`

- The rig folder is always `.oughta/rigs/<name>/`. It holds the rig's Starlark file, always named **`rig.star`**, plus any helpers and sample data. A folder there holding only ignored files, such as `state/`, isn't a rig folder.
- **A rig declares its functions in `main()`**, which returns a `Rig` built step by step. Functions can have any names:

  ```python
  def judge_value(value: int) -> Verdict:            # shared decision logic
      if value <= 10:
          return Verdict.Pass
      return Verdict.Fail("value is %d, limit is 10" % value)

  def changed(ctx: CueContext) -> bool: ...
  def measure(ctx: ProbeContext, FOO_HOST: str) -> Verdict:
      return judge_value(int(ctx.run_command(["foo", "--host", FOO_HOST]).value.standard_output.strip()))
  def measure_case(ctx: ProbeContext, param: int) -> Verdict:
      return judge_value(param)

  def main() -> Rig:
      return (
          Rig()
          .cue(changed)
          .probe(measure, timeout_in_ms = 300000)
          .drill_probe(measure_case, cases = [
              (3,  Verdict.Pass),
              (42, Verdict.Fail("limit is 10")),
          ])
      )
  ```

- **`main()`** takes no arguments and returns a `Rig`. Each method returns a new `Rig`. A multi-line chain is wrapped in parentheses (Starlark has no line continuation). `oughta` calls `main()` only on the rig it's running; loading a rig with `load()` just runs its top level, which only defines things.
- **`.probe(fn, timeout_in_ms = 60000)`** is required. `timeout_in_ms` is optional: how long the probe may run, in milliseconds (a positive integer, at most 2147483647, as for `run_command`).
- **`.cue(fn)`** is required **if and only if** the ought's `checked` isn't `always`. Cues have a fixed 1-second timeout; a cue that goes over is run once more after the rest of the run (see Timeouts). A cue only answers "should we look now?" and must be very fast: `ctx.hash_files`, a date check, reading the rig's store. Slow work belongs in the probe.
- **`.drill_probe(fn, cases = [...])`** is optional. It declares what `oughta drill` runs instead of the real probe; without it, `oughta drill` falls back to the real probe. It's a parameterized test:
  - `fn` takes a parameter named `param`, and optionally `ctx` and UPPERCASE environment variables, and returns a `Verdict`. `oughta drill` calls it once per case, passing the case's input as `param`.
  - `cases` is a list of `(input, expected)` pairs. `input` is any value matching `param`'s declared type: a plain value, or a `record` for structured input (`DataSchema = record(a = int, b = int)`). `expected` is a verdict kind (`Verdict.Pass`, `Verdict.Fail`, `Verdict.Unknown`), which matches a verdict of that kind whatever its reason, or `Verdict.Fail("text")` or `Verdict.Unknown("text")`, which matches only a verdict of that kind whose reason contains `text`, letter case included. A sample meant to break one rule can fail for another, such as a typo in it: expecting a text makes that a mismatch, where a bare `Verdict.Fail` would pass the drill and leave the rule untested. `Verdict.Error` can't be expected: a case that errors stops the drill.
  - At least one case must expect `Pass` and at least one must expect `Fail`.
  - Every case input is checked against `param`'s declared type when the rig is loaded.
  - Drills have a fixed 5-second timeout per ought.
  - Missing `param`, fewer than the required cases, or a mistyped case makes the ought `BROKEN`.
- **Rules:** each method at most once. A missing `main()`, a repeated method, or a missing or disallowed part makes the ought `BROKEN`, with the error and its location. `main()` is covered by `rig_hash` like the rest of the rig, so changing a timeout makes the ought `MODIFIED` until re-locked.

## Execution

- **Readings run in parallel**, up to one per CPU the system reports. Probes that can't share a resource (a port, a device, a test database) serialize it themselves or share one fixture (see Shared fixtures).
- **Rigs run in the Starlark interpreter built into `oughta`**, the same way on Linux, macOS and Windows. A command the rig runs that isn't installed gives a `CommandError` (`NotFound`), never a silent skip. Rig files may use any line endings and may start with a UTF-8 byte order mark.
- **Commands run only through `ctx.run_command`**: working directory the project root unless `working_directory` names a folder in it, standard input closed unless `standard_input` gives it text, and a **minimal environment** plus the variables the function declared (see Environment variables). The minimal environment is `PATH`, `HOME`, `LANG`/`LC_*`, `TMPDIR` and `OUGHTA_IS_RUNNING=<canonical project root>`, plus on Windows `SystemRoot`, `PATHEXT`, `TEMP`, `TMP`, `USERPROFILE`, `COMSPEC`, `ProgramData` (rustc needs it to find the MSVC linker), `LOCALAPPDATA` and `APPDATA` (Go and the Python launcher need them). Their values are passed as they are, even when they aren't valid Unicode. The first argument is resolved through `PATH` (and `PATHEXT` on Windows, so `npm` finds `npm.cmd`; unset or empty, it's `.COM;.EXE;.BAT;.CMD`); a relative `PATH` entry is relative to the working directory, wherever `oughta` was started. Arguments reach the program as given: no shell expands, splits or joins them. Their output goes back to the rig, not into state.
- **`print()` output** from the rig is captured and stored with the reading. It's shown on `FAIL`/`ERROR` or with `-v`. Human output shows it and reasons without escape sequences, control characters other than newlines and tabs, or bidirectional controls, so a rig can't color or clear the screen or reorder how a line reads; `--format json` keeps them. Text from the project is shown the same way in human output and error messages: intents and `checked` texts in `oughta lock`'s summary, rig folder names, and what an error quotes from a spec, lock or audit file.
- **Output cap:** each stream of `run_command` (`standard_output`, `standard_error`) and the rig's `print()` output are capped at 1 MiB, keeping the **last** 1 MiB, from its first whole character. Truncated text starts with a line `[oughta: N earlier bytes dropped]`.
- **Timeouts:** cues 1 second, fixed; probes `timeout_in_ms` from `.probe` (default 60000); drills 5 seconds per ought, fixed. A `run_command` call can set its own `timeout_in_ms` (at most 2147483647), within the time the function has left; when it runs out, the command and every process it started are killed (on Unix, not one that left its process group: `oughta help reference/guarantees`). Run `git status` and `git diff` with `--no-optional-locks`: killed, they can leave `.git/index.lock` behind and block the next git command. A cue that goes over its second is run once more after the run's other cues and probes have finished, with nothing else of that run running; what the first try wrote to the store is discarded. Only if it goes over again is the reading `ERROR` (E0420), and the time shown is the second try's. A machine that was briefly busy then doesn't make a reading `ERROR`. Loading the rig and calling `main()` get 5 seconds, both when checking drift and in a reading; a rig that takes longer is `BROKEN` when checking drift, and its reading is `ERROR (timeout)`: keep top-level code and `main()` trivial. When time runs out, the verdict is `ERROR (timeout)`: a command still running is killed with every process it started, and processes that earlier commands left running are killed at the end of the run, like those of every reading (G7). Pure Starlark code is stopped too, before its next statement. Work that runs no statement (typechecking that grows without end, one long built-in call) can't be stopped there: 5 seconds after the limit, `oughta` stops the whole command with E0421, killing every process rigs started and writing nothing (`oughta help reference/guarantees`).
- A reading must not modify `oughts/`, the lock, or the hashed files of `.oughta/rigs/`, `.oughta/shared/` and `.oughta/audits/`, nor its own `state/`. It persists only through the rig's store. Commands that need temporary files make a folder of their own in the system's temp directory, never in the project; a function gets its path by declaring `TMPDIR` (`TEMP` on Windows) as an environment variable parameter with a default.

## Rig language: Starlark

- **Rigs are written in Starlark**, a small, deterministic, Python-like language built into `oughta`.
- **Types are required, always.** Every function in a rig must annotate all its arguments and its return type (`def check(value: int) -> Verdict:`). `oughta` runs Starlark's static typechecker on every rig before evaluating it, and types are also checked at runtime. A missing annotation or a type error makes the ought `BROKEN`, with the error and its location. These forms work: `str`, `int`, `float`, `bool`, `None`, `list[T]`, `dict[K, V]`, `(int, int)` and `tuple[T, ...]`, unions such as `int | float`, `x: int | None = None`, `-> int | None`, records and `typing.Any`.
- **The dialect is standard Starlark plus type annotations:** no `while` loops, no recursion, no lambdas, no f-strings (use `%` or `.format()`), no `try`/`except`, no `if` or `for` at the top level of a file; `for` over finite values only.
- **Nesting is limited to 100 levels.** Open brackets (`(`, `[`, `{`) and indentation levels count together, outside strings and comments. A `rig.star` or loaded file nested deeper makes the ought `BROKEN`, naming the file and line: flatten it with helper functions or variables. Likewise, one expression or `if` may chain at most 1000 operators, calls, attribute reads and `elif`s, counting those of the expressions around it.
- **Every rig must work on Linux, macOS and Windows.**

### Context

Everything that is part of `oughta`'s API reaches a rig through its context, passed to the rig's functions as `ctx`. Each role has its own context type, which says what the function is for:

| Type | For |
|---|---|
| `CueContext` or `CueContext[T]` | The `ctx` of a cue |
| `ProbeContext` or `ProbeContext[T]` | The `ctx` of a probe or drill probe |
| `Context` or `Context[T]` | The `ctx` of a helper: it accepts the context of either role and has only the members both have |

`T` is the store's type (see Store). A cue or probe whose `ctx` is typed with another role's context, or with `Context`, makes the ought `BROKEN`, saying the type to use. Both roles have these members, and a `ProbeContext` also has `use_shared_fixture` (see Shared fixtures):

```python
ctx.ought_name                     # str: the ought this rig belongs to
ctx.current_time                   # Time: .date_iso, .hour_of_day, .day_of_week (int, 1 = Monday … 7 = Sunday), .unix_time_in_ms
ctx.previous_reading               # PreviousReading or None: .verdict_kind (VerdictKind), .read_at (Time), .last_passed_at (Time or None)
ctx.read_store()                   # T or None, with a context typed with T
ctx.write_store(value)             # takes a T; kept only on PASS, FAIL or SKIPPED
ctx.run_command(arguments, timeout_in_ms = None, working_directory = None, standard_input = None)
                                   # Result: Ok(CommandOutput) or Err(CommandError)
ctx.read_file(path)                # Result: Ok(str) or Err(CommandError); path relative to the project root
ctx.list_files(path)               # Result: Ok(list[str]) or Err(CommandError): the files under path, "." for all
ctx.hash_files(paths)              # Result: Ok(str) or Err(CommandError): one "sha256:" digest of those files
ctx.create_context_for_rig(name, subject_root = None)
                                   # a context for another rig, to call its loaded functions
ctx.use_shared_fixture(fixture)    # ProbeContext only. Result: Ok(the fixture's value) or Err(SharedFixtureError)
```

Pass the first argument of each member by position: by name, the typechecker refuses it and the ought is `BROKEN`, or the reading is `ERROR` where the typechecker can't see the call (through `typing.Any`). `timeout_in_ms`, `working_directory`, `standard_input` and `subject_root` can be passed by name.

- **`current_time`** is a snapshot taken when the run starts, so every rig in one run sees the same time. It's local time as the OS reports it (set `TZ` in a crontab if it matters). To compare dates, turn them into day numbers, so "at most 14 days ago" is `days(ctx.current_time.date_iso) - days(last) <= 14`:

  ```python
  # Days since 1970-01-01 for a "YYYY-MM-DD" date.
  def days(date_iso: str) -> int:
      y, m, d = [int(part) for part in date_iso.split("-")]
      if m <= 2:
          y -= 1
      era = y // 400
      yoe = y - era * 400
      doy = (153 * (m + 9 if m <= 2 else m - 3) + 2) // 5 + d - 1
      return era * 146097 + yoe * 365 + yoe // 4 - yoe // 100 + doy - 719468
  ```
- **`previous_reading`** is the ought's last reading. It's `None` if the ought has never been read, or if its last reading was taken under a different intent, `checked` or rig than the current ones.
- **`run_command`** is the one universal capability. `arguments` is a list (never a shell string). On Windows, a `.bat` or `.cmd` program runs through `cmd.exe`, which gets each argument quoted and never expanded (`%PATH%` arrives as `%PATH%`); an argument it can't take safely, such as one with a line break, gives a `CommandError`: the program couldn't start.
- **`working_directory`** is a folder relative to the project root (or `subject_root`) to run the command in, as `"web"` for `npm test` in `web/`. A first argument that is a path is still from the project root. A missing folder gives `Err` with kind `"NotFound"`, a file `"CouldNotStart"`, and a path with `..` or an absolute path `ERROR`.
- **`standard_input`** is text written to the command's standard input, which is then closed: a prompt, answers for an interactive tool, text for a filter. Input and output of any size don't wait on each other, and a command that exits or times out without reading all of it returns as it would without it. Without it, standard input is closed from the start.
- **Errors are values, never exceptions.** `run_command` returns a `Result`: `.is_ok`, `.value`, `.error`. `Ok` holds a `CommandOutput` (`.exit_code`, `.standard_output`, `.standard_error`); a non-zero exit code is **not** an error. `Err` holds a `CommandError` (`.kind`: `"NotFound"`, `"CouldNotStart"` or `"TimedOut"`; `.message`). Reading `.value` of an `Err`, or `.error` of an `Ok`, gives `ERROR`.
- **No member judges for the rig.** A rig turns the `Result` of `run_command` into a verdict itself: typically `Verdict.Unknown` with the error's message for an `Err`, and `Verdict.Fail` or `Verdict.Pass` by the exit code and output. When several rigs judge commands the same way, put that function in `.oughta/shared/` and load it from each.
- **Parsing output:** rigs get Starlark's built-in `json` module (`json.decode(...)`, `json.encode(...)`).
- **Parsing YAML:** `yaml.decode(text)` reads one YAML document, such as a CI workflow or a Kubernetes manifest, into the values `json.decode` gives for the same data as JSON, with the parser and rules of the spec (YAML 1.2: `on` and `yes` are text; no key twice). A key that is a number or a bool is its text, as in JSON, and a number with a leading zero (`0644`), which YAML versions read differently, is the text as written. Invalid YAML, several documents, `.nan`, `.inf` and a tag of the file's own (`!Ref`) give `ERROR` naming the line.
- **Parsing CSV:** `csv.decode(text)` reads CSV text as RFC 4180 describes it into a list of rows, each a list of strings: fields are separated by commas, lines end with CRLF or LF, and a quoted field can hold commas, line ends and a quote written twice (`""`). No field is converted and no row is treated as a header: if the file has one, it's the first row (`rows[0]`, then `rows[1:]`). A byte order mark at the start is dropped, the last line end adds no row, and an empty line is a row with one empty field. An unclosed quote, a quote in a field that doesn't start with one (`a"b`) and text after a field's closing quote (`"a"b`) give `ERROR` naming the line.
- **`read_file`** reads a text file relative to the project root (no `..`, no absolute paths) and returns a `Result` holding a `str`. A missing file gives `Err` with kind `"NotFound"`; any other read failure gives `"CouldNotStart"`, and so does a file larger than 16 MiB: a rig never judges part of a file. A path with `..` or an absolute path gives `ERROR`.
- **`list_files`** lists the files under a folder relative to the project root (`"."` for the whole project), recursively, or gives a single file itself, as a `Result` holding a `list[str]`: paths from the project root with `/`, sorted. It leaves out `.git` and whatever the project's own `.gitignore` files match, as the hashed set does (`oughta help guide/hashing-boundary`), so committed and uncommitted files are listed alike, with no git and no commit needed. A symbolic link is listed by its own path, never followed into. A missing path gives `Err` with kind `"NotFound"`; a path with `..` or an absolute path gives `ERROR`.
- **`hash_files`** takes a list of such paths and returns a `Result` holding one `"sha256:..."` digest of the path and exact bytes of every file `list_files` gives for any of them, whatever their order. It changes when any of those files is added, deleted, renamed or edited, even only in its line endings, and stays the same otherwise: store it in a cue and compare it with the stored one to fire on any change to what the probe reads, as the example rig in `oughta help rig` does. Files are streamed, not loaded whole, so large and binary files are fine. A missing path gives `Err` `"NotFound"`, a file it can't read `"CouldNotStart"`, and running out of the function's time `"TimedOut"`; a path with `..` or an absolute path gives `ERROR`.
- **`create_context_for_rig`** returns a context for another concrete ought with drift `OK`, to pass to functions loaded from its rig. With `subject_root` (an absolute path, normally a temporary copy), it runs commands and reads files there instead of the project root. Its store is read-only, nothing is recorded for that ought, and it runs within the caller's time. If the calling rig loaded that rig (`load("rig:NAME", ...)`), the store reads and writes as that rig's store type, records included; otherwise it reads as plain JSON values, a record as a dict. The typechecker sees it as `typing.Any`, so it can be passed to a loaded function whatever context type that function declares.

### Environment variables

A rig function that `oughta` calls (cue, probe or drill probe) declares the environment variables it needs as typed parameters after `ctx`, and `oughta` passes exactly those, matched by name. They must be typed `str`. Optional ones have a default. A required variable that isn't set gives `ERROR` naming it, and so does one whose value isn't valid Unicode. On Windows, names match case-insensitively. Calls made through `create_context_for_rig` get nothing injected.

```python
def measure(ctx: ProbeContext, FOO_HOST: str, FOO_PORT: str = "8080") -> Verdict: ...
```

| Parameter name | Receives |
|---|---|
| `ctx` | The context: `CueContext` for a cue, `ProbeContext` for a probe or drill probe |
| `param` | A drill case's input (drill probes only) |
| UPPERCASE (`FOO_HOST`) | The environment variable of that name |

Any other parameter name, or `param` on a cue or probe, makes the ought `BROKEN`.

### Store

Each rig can keep **one value between readings**, declared with a type parameter on the context: `CueContext[T]`, `ProbeContext[T]` and, in helpers, `Context[T]`:

```python
Store = record(last_commit = str, run_count = int)

def changed(ctx: CueContext[Store]) -> bool:
    store = ctx.read_store()                  # a Store, or None if nothing is stored yet
    ...
    ctx.write_store(Store(last_commit = head, run_count = 1))
```

- The store's type is any JSON-compatible type: a `record`, or a plain `str`, `int`, `float`, `bool`, `None`, `list[...]` or `dict[str, ...]`, nested in any way (records holding records, lists of records). Writing a value JSON can't keep, such as a tuple or a dict whose keys aren't strings, gives `ERROR`. A function that doesn't use the store takes a context without `T`, such as `ProbeContext`. All functions in one rig that use the store declare the same `T`.
- The whole value is read and written at once. No keys. Writing a value nested more than 100 levels deep gives `ERROR` too.
- Changing the rig starts fresh: under different hashes, with a value that no longer matches the declared type, or when unreadable, the store reads as `None`.
- Changes are kept only when the outcome is `PASS`, `FAIL` or `SKIPPED`. Drill probes see `read_store()` → `None` and `previous_reading` → `None`; their writes are discarded.

### Loading

- `load("lib/parse.star", "parse")` loads a helper file from the rig's own folder, always relative to the rig folder's root. `..` and absolute paths aren't allowed, and a path must name the file exactly as on disk, letter case included, on every platform.
- `load("shared:git/diff.star", "changed_files")` loads a file from `.oughta/shared/`, with the same path rules. A plain relative `load()` inside a `shared/` file also starts from `.oughta/shared/`. A function there can build a whole `Rig`, closing over its parameters, so for rigs that differ only in a path or a number, each rig's `main()` is one call.
- `load("rig:only_a_to_b", "probe")` loads another ought's `rig.star` by the ought's name. Its top level runs; its `main()` isn't called. The loaded rig's folder becomes part of the loading rig's `rig_hash`. A name that isn't a concrete ought makes the loading ought `BROKEN`.
- A load loop makes the ought `BROKEN`.
- A value of a record type from a loaded file can be returned, passed and used without loading the type's name; load the name only to annotate or construct it.

### Shared fixtures

A shared fixture is a value that several probes need and that is slow to make, such as the result of a crawl or of a test suite: `oughta` makes it once per run, when a probe first asks for it, and gives every probe of that run the same value.

```python
# .oughta/shared/site.star
def crawl_documentation_site(ctx: SharedFixtureContext) -> dict[str, int]:
    output = ctx.run_command(["python", "tools/crawl.py", "docs/site"])
    if not output.is_ok:
        fail(output.error.message)
    return json.decode(output.value.standard_output)

PAGE_STATUS_BY_PATH = SharedFixture(crawl_documentation_site, timeout_in_ms = 120000)
```

```python
# .oughta/rigs/no_broken_pages/rig.star
load("shared:site.star", "PAGE_STATUS_BY_PATH")

def probe(ctx: ProbeContext) -> Verdict:
    page_status_by_path = ctx.use_shared_fixture(PAGE_STATUS_BY_PATH)
    if not page_status_by_path.is_ok:
        return Verdict.Unknown(page_status_by_path.error.message)
    broken = [path for path, status in page_status_by_path.value.items() if status >= 400]
    if broken:
        return Verdict.Fail("broken pages: " + ", ".join(sorted(broken)))
    return Verdict.Pass
```

- **`SharedFixture(create_value, timeout_in_ms = N)`** declares a fixture. It's written only at the top level of a file in `.oughta/shared/`, bound to a name; anywhere else the ought that loads it is `BROKEN`, saying where to move it. Both arguments are required: the function that creates the value, which takes one parameter, `ctx: SharedFixtureContext`, and how long it may run, in milliseconds (as for `.probe`). A fixture holds no state: its file and the name it's bound to identify it, so two declarations are two fixtures, even with the same function.
- **`ctx.use_shared_fixture(fixture)`** returns a `Result`. `Ok` holds the value, frozen: changing it in place gives `ERROR`. `Err` holds a `SharedFixtureError` (`.kind`: `"Failed"` or `"TimedOut"`; `.message`).
- **Created once per run.** The first probe that asks starts the creation; every probe that asks, that one included, waits for it, within its own time limit: a probe whose limit passes while it waits is `ERROR (timeout)`, and the creation goes on for the others. Contexts made with `create_context_for_rig` use the same fixtures. Each run creates its values anew; nothing is kept between runs.
- **The value must be JSON**, as the store: `str`, `int`, `float`, `bool`, `None`, lists and dicts with `str` keys, nested at most 100 levels. Anything else, such as a tuple or a record, gives `Err` of kind `Failed`, saying so.
- **Errors are the same for every probe of the run.** A runtime error or `fail()` in the function, or a value that isn't JSON, gives `Err` of kind `Failed` with the error; running out of its `timeout_in_ms` gives `TimedOut`. Neither is retried within the run.
- **`SharedFixtureContext`** has only `run_command`, `read_file`, `list_files`, `hash_files` and `current_time` (the run's), as a probe's context has them: commands run in the project root with the minimal environment, and are killed with every other process at the end of the run. It has no store, no ought name and no previous reading, and the function gets no environment variables, so the value is the same whichever probe asks first. `print()` output of the function isn't kept.
- **Only probes use fixtures.** A cue can't: its `CueContext` has no `use_shared_fixture`, and a cue calling it makes the ought `BROKEN`. `oughta drill` and the drill gate of `oughta lock` create no fixture: there `use_shared_fixture` gives `ERROR`, so a drill probe gets its input only through `param`.
- The run waits for every creation it started to end before it hashes the boundary again and writes its readings. Like a rig, a function still running 5 seconds after its limit without reaching a statement stops the command with E0421.

### Example cues

```python
# backups_fresh: "once a day, in the morning"
def cue(ctx: CueContext) -> bool:
    now = ctx.current_time
    last = ctx.previous_reading
    if now.hour_of_day < 6:
        return False
    # look once a day, and keep looking while the last reading didn't pass
    return last == None or last.verdict_kind != Verdict.Pass or last.read_at.date_iso != now.date_iso

def main() -> Rig:
    return Rig().cue(cue).probe(probe)       # probe not shown
```

```python
# only_a_to_b: "every time an import statement is added"; the store holds the last commit checked
def cue(ctx: CueContext[str]) -> bool:
    head = ctx.run_command(["git", "rev-parse", "HEAD"]).value.standard_output.strip()
    base = ctx.read_store()
    ctx.write_store(head)                    # kept only on PASS, FAIL or SKIPPED
    if base == None:
        return True                          # never checked: look now
    last = ctx.previous_reading
    if last == None or last.verdict_kind != Verdict.Pass:
        return True                          # not passing: keep looking, even for uncommitted edits
    diff = ctx.run_command(["git", "--no-optional-locks", "diff", base, "--", "src/a"]).value.standard_output   # includes the working tree
    return "\n+import " in diff or "\n+from " in diff

def main() -> Rig:
    return Rig().cue(cue).probe(probe)       # probe not shown
```

## Results

**Cue** returns a `bool`: `True` runs the probe, `False` gives `SKIPPED`.

**Probe** returns a **`Verdict`**:

| Returned | Verdict |
|---|---|
| `Verdict.Pass` | `PASS` |
| `Verdict.Fail(reason)` | `FAIL` |
| `Verdict.Unknown(reason)` | `UNKNOWN`: couldn't tell (sensor offline, network down, tool missing) |

- **Reasons are required** for `Fail` and `Unknown`, and must not be empty or only whitespace.
- **`ERROR` can't be returned.** It comes only from a runtime error (a missing required environment variable is one), Starlark's `fail()`, a timeout, or a value of the wrong type, and for every reading of a run during which the boundary was modified.
- **Verdict kinds.** Uncalled, `Verdict.Pass`, `Verdict.Fail`, `Verdict.Unknown` and `Verdict.Error` are kinds, used for comparisons and drill expectations. A returned `Verdict.Pass` behaves exactly like a called `Verdict`: it has `.kind` (`Verdict.Pass`) and `.reason` (`""`). Compare through `.kind` (`v.kind == Verdict.Fail`): comparing a verdict itself with `Verdict.Fail`, `Verdict.Unknown` or `Verdict.Error` makes the ought `BROKEN`, or gives `ERROR` where the typechecker can't see it. `Verdict.Pass` is a verdict too, so `v == Verdict.Pass` is `True` exactly when `v` passes. Only `Verdict.Fail` and `Verdict.Unknown` are called: calling a verdict, a kind read from `.kind`, `Verdict.Pass` or `Verdict.Error` makes the ought `BROKEN`.

## Meta-oughts

An ought's subject can be other oughts. Meta-oughts are ordinary oughts: same spec, same rigs, same lock. What their rigs can use:

- **Read-only commands:** `oughta status --format json` and `oughta history --format json`, run with `ctx.run_command`. They answer at once, even while `oughta lock` or a run is in progress. Their fields: `oughta help reference/json-output`.
- **Another rig's functions:** `load("rig:NAME", "probe")`, then call them with `ctx.create_context_for_rig("NAME")` as their `ctx`. That ought must have drift `OK`; otherwise the call gives `ERROR` naming its drift. Nothing is recorded for it, its store is read-only, and the call runs within the caller's time limit.
- **A copy of the subject:** `ctx.create_context_for_rig("NAME", subject_root = PATH)` runs that rig's commands and file reads in `PATH`, an absolute path to a temporary copy. Mutation testing always mutates a copy, never the working tree.

`oughta run`, `drill`, `lock` and `init` refuse to run inside a rig of the same project; load the rig instead. `oughta lock` proves rigs with a drill probe can fail; a meta-ought such as `every_probe_can_fail` covers proof against the real subject and rigs without a drill probe.

## Hashing boundary

> `oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. Anything your rig depends on outside them (packages, toolchains, system tools) is protected only when pinned in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin: changes to an unpinned dependency will not show as drift. Everything that decides your verdict must be inside them. Running the subject to observe what it does (its program, its scripts) is what a probe is for; code that judges the subject (a native test suite, a checking script) runs from outside them only when your ought is about that code, never to check a behavior, or a weakened check won't show as drift.
