# Building rigs

How to build, check and lock the rig of a concrete ought. A rig is `.oughta/rigs/<name>/rig.star` plus any helpers and sample data in that folder. `<name>` is the ought's own name, its key, not its path: `one_csv_writer` under `architecture` gets `.oughta/rigs/one_csv_writer/`. The full interface is in `oughta help contract`.

## The cycle

1. **Find the work.**

   ```text
   oughta status --drift MISSING,STALE,MODIFIED,BROKEN --format json
   ```

   Each concrete entry has `drift`, `intent` and `checked`. Entries needing work add `rig_exists` (when true, edit the rig instead of rewriting it); `MISSING` and `STALE` ones add `needs`: `probe` (the intent is new or changed), `cue` (`checked` is new or changed). An entry ends with `detail` when its line in human output has one, such as a `BROKEN` rig's error with its location. Every field of the JSON output: `oughta help reference/json-output`.

   | Drift | What to do |
   |---|---|
   | `MISSING` | Build the rig: a probe, plus a cue unless `checked` is `always`. |
   | `STALE` | Rebuild what changed: the probe for the intent, the cue for `checked`. |
   | `MODIFIED` | The rig changed since it was locked. Review the change against the intent, then lock it. |
   | `BROKEN` | Fix the rig. `detail` gives the error and its location. |

2. **Write the rig, with a drill probe** whose cases include at least one expecting `Pass` and one expecting `Fail`.

3. **Show the probe catches the problem.** Repeat until it shows `DRILL PASS`:

   ```text
   oughta drill NAME --drift MISSING
   ```

   Use the ought's drift (`MISSING`, `STALE` or `MODIFIED`). The exit code stays 1 while the ought drifts, and the last line says a `DRILL PASS` with drift doesn't count until locked: read the result, not the exit code.

4. **If the probe can run now, show the behavior is really missing.** It should `FAIL`:

   ```text
   oughta run NAME --skip-cue --drift MISSING -v
   ```

   When the check calls the subject's code, such as tests compiled against a crate's API, add a stub of the API first: a stub that compiles and does the wrong thing (returns a fixed value), so the red run fails on the assertions, not on compiling. A compile error would also come from a typo in the check.

   For a rig without a drill probe, this is the red step. If the probe can't run now (slow, manual, or tied to one place or time), step 3 is the red step on its own.

   **A requirement that already holds** ("keep the tests passing") reads `PASS` here, and that's fine: for decisions made in Starlark, its drill cases (step 3), including one expecting `Fail`, are the red step. When code the probe runs decides the verdict (a script, tests in the rig folder, a checker), or the rig has no drill probe, show it can fail on a temporary broken copy of the subject instead (`oughta help cookbook/meta_ought`), never by breaking the working tree.

5. **Lock it.**

   ```text
   oughta lock NAME
   ```

   `lock` re-runs the drill cases and refuses on any mismatch. Locking means "this rig matches this intent", not "it passes". Relay the requirement-change summary it prints to the human.

6. **Green.** Change the subject until this passes:

   ```text
   oughta run NAME
   ```

   Add `--skip-cue` if the cue says not now. Never change the intent or the rig to get there.

7. **Refactor**, staying green, then run the affected part of the tree: `oughta run PARENT`, or `oughta run`.

   A refactor that moves what a rig calls (a function, a file, a command) updates only that reference in the rig and keeps its cases; then `oughta run NAME --drift MODIFIED`, `oughta lock NAME`, and relay "rig changed, intent unchanged".

## Writing rigs in Starlark

Starlark looks like Python. These Python habits are errors:

- **Every function annotates all its parameters and its return type:** `def judge(files: dict[str, str]) -> Verdict:`. A missing annotation makes the ought `BROKEN`.
- A cue's `ctx` is a `CueContext`, a probe's or drill probe's a `ProbeContext` (`CueContext[T]` and `ProbeContext[T]` with a store of type `T`). A helper that both call takes a `Context` (or `Context[T]`).
- No `while`, no recursion, no `try`/`except`, no lambdas, no f-strings (use `%` or `.format()`), no `if` or `for` at the top level (put them in functions). To walk nested data, keep an explicit stack and loop `for _ in range(LIMIT):`, breaking when the stack is empty.
- No widths or precision in `%` or `.format()` (`%02d`, `%.2f`): pad with `("00" + str(n))[-2:]`, and keep money in integer cents.
- Fewer built-ins: `len`, `range`, `sorted`, `reversed`, `min`, `max`, `any`, `all`, `enumerate`, `zip`, the string methods and `json` are there; there's no builtin `sum` or `set` (loop instead). The [Starlark spec](https://github.com/bazelbuild/starlark/blob/master/spec.md#built-in-constants-and-functions) lists them all.
- Types: `X | None` and `typing.Any` work; `tuple[int, int]` isn't a type (write `(int, int)`, `tuple[int, ...]`, or use a record). A record can't be changed after it's made. `*args` and `**kwargs` are checked as a whole tuple or dict, not per element: annotate them `typing.Any` (`*rows: str` is `BROKEN`). `type(x)` gives `"string"`, `"int"`, `"list"`, `"dict"`, `"NoneType"`.
- Errors are values: `ctx.run_command` returns a `Result` (`.is_ok`, `.value`, `.error`); a non-zero exit code is not an error. Check `.is_ok` before `.value`, and turn the result into a verdict yourself; a function several rigs share goes in `.oughta/shared/`, loaded with `load("shared:FILE.star", "NAME")`.
- `Verdict.Pass` is returned uncalled. `Verdict.Fail("reason")` and `Verdict.Unknown("reason")` need a non-empty reason. `ERROR` can't be returned; it comes from a runtime error, `fail()`, a timeout or a wrong type.
- Compare verdicts by kind: `v.kind == Verdict.Fail`, `ctx.previous_reading.verdict_kind != Verdict.Pass`.
- `main()` takes no arguments and returns a `Rig`. Wrap a multi-line chain in parentheses.
- A function in `.oughta/shared/` can build a whole `Rig`, closing over its parameters, so for rigs that differ only in a path or a number, each rig's `main()` is one call (`return value_rig(1)`).

## Every platform

Every rig must work on Linux, macOS and Windows. Pass commands as a list, never a shell string. Read files with `ctx.read_file`, not `cat`; list and fingerprint them with `ctx.list_files` and `ctx.hash_files`, not `git` or `find`. Don't rely on a shell.

## The hashing boundary

> `oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. Anything your rig depends on outside them (packages, toolchains, system tools) is protected only when pinned in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin: changes to an unpinned dependency will not show as drift. Everything that decides your verdict must be inside them. Running the subject to observe what it does (its program, its scripts) is what a probe is for; code that judges the subject (a native test suite, a checking script) runs from outside them only when your ought is about that code, never to check a behavior, or a weakened check won't show as drift.

- Editing anything in `.oughta/shared/` makes every rig `MODIFIED`. Keep `shared/` small and stable; keep rigs self-contained.
- A pin only counts if the rig runs inside it, for example `ctx.run_command(["nix", "develop", "-c", ...])`. A tool run from `PATH` (`python`, `node`, `bash`, `cargo`) is unpinned and unprotected: a change to it won't show as drift. That's the rig writer's choice; pin it when the ought must not pass on a different version (`oughta help cookbook/pinning`).
- No symlinks in the rig folder or `shared/`: a symlink makes the ought `BROKEN`.
- Native test suites are part of the subject. Run one only for an ought about the suite (`oughta help cookbook/native_tests`); to check a behavior a native test covers, check the behavior itself in the rig, or move that test into the rig folder and run it from there. When a probe runs a test outside the boundary, `oughta run` and `oughta lock` add a line under its ought saying so; an ought about the suite can ignore it. If a native test tool picks up `.oughta/`, add an ignore rule for it in that tool's config.

## What the tool enforces

| Rule | How |
|---|---|
| No locking a rig whose logic is broken | `oughta lock` runs the drill cases and refuses on any mismatch. It never runs the real probe. |
| No silently editing a rig | A changed rig is `MODIFIED`: not read, and failing every run, until re-locked. The lock summary names it on its "Rig changed, intent unchanged" line. |
| Nothing unimplemented slips through | Drift counts as not passing: `oughta run` and `oughta drill` exit 1. |
| Intent changes reach the human | Editing an intent or `checked` makes the ought `STALE` until re-locked; `oughta lock` prints every added, changed, deactivated, renamed and removed ought. |
| Nothing else broke | CI runs `oughta drill` on the whole spec. |

Not enforced, and checked by audits (`oughta help audit`): probes that can actually fail when a rig has no drill probe, drill probes that exercise the same logic as the real probe, cues that re-fire while the last verdict isn't `PASS`, and probes that only look.

## A rig

The ought:

```yaml
domain_has_no_framework_imports:
  intent: Code in src/domain/ never imports from the web framework or the database driver.
  checked: whenever a file in src/domain/ changes
```

Its rig, `.oughta/rigs/domain_has_no_framework_imports/rig.star`:

```python
FORBIDDEN = ["flask", "sqlalchemy"]

# The decision logic, shared by the probe and the drill probe.
def find_imports(files: dict[str, str]) -> list[str]:
    found = []
    for path in sorted(files):
        for line in files[path].splitlines():
            words = line.strip().replace(".", " ").split(" ")
            if len(words) > 1 and words[0] in ["import", "from"] and words[1] in FORBIDDEN:
                found.append("%s imports %s" % (path, words[1]))
    return found

def judge(files: dict[str, str]) -> Verdict:
    found = find_imports(files)
    if found:
        return Verdict.Fail("; ".join(found))
    return Verdict.Pass

# The cue: the store holds a fingerprint of what the probe reads: the name and contents of every
# file in src/domain, committed or not. Any change to it fires, including a revert in the working
# tree.
def changed(ctx: CueContext[str]) -> bool:
    hashed = ctx.hash_files(["src/domain"])
    if not hashed.is_ok:
        return True                                  # can't tell: look
    base = ctx.read_store()
    ctx.write_store(hashed.value)                    # kept only on PASS, FAIL or SKIPPED
    last = ctx.previous_reading
    if base == None or last == None or last.verdict_kind != Verdict.Pass:
        return True                                  # never checked, or not passing: keep looking
    return base != hashed.value

def probe(ctx: ProbeContext) -> Verdict:
    listed = ctx.list_files("src/domain")
    if not listed.is_ok:
        return Verdict.Unknown(listed.error.message)
    files = {}
    for path in listed.value:
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Unknown("can't read %s: %s" % (path, text.error.message))
        files[path] = text.value
    return judge(files)

def drill_case(param: dict[str, str]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(changed)
        .probe(probe, timeout_in_ms = 10000)
        .drill_probe(drill_case, cases = [
            ({"src/domain/order.py": "from decimal import Decimal\n"}, Verdict.Pass),
            ({"src/domain/order.py": "import sqlalchemy.orm\n"}, Verdict.Fail),
            ({"src/domain/user.py": "from flask import request\n"}, Verdict.Fail),
        ])
    )
```

An ought with `checked: always` has no cue: `Rig().probe(probe)` plus any drill probe.

## Cues

- A cue answers "should we look now?" and returns `True` or `False`. It has a fixed 1-second timeout: `ctx.hash_files`, a `git diff`, a date check, reading the store. Network calls and slow work go in the probe. A cue that goes over is run once more after the rest of the run, on its own; only a second timeout makes the reading `ERROR` (E0420).
- `.cue(fn)` is required if and only if `checked` isn't `always`.
- **A cue must fire on any relevant change while the last verdict isn't `PASS`.** Check `ctx.previous_reading` as in the example. A cue that only fires on new problems never re-reads after a fix.
- `ctx.previous_reading` is `None` when the ought was never read under the current intent, `checked` and rig.
- Fingerprint what the probe actually reads. If the probe reads the working tree, a stored commit isn't enough: a change reverted in the working tree would never fire the cue. The example stores `ctx.hash_files` of the folder the probe lists with `ctx.list_files`: the name and contents of every file in it, committed or not, without running git.
- A cue runs only when something runs `oughta run`. For a `checked` tied to an event (`before every push`, `after every deploy`), set up what runs it at that event, such as a git hook: `oughta help cookbook/invoking`.

## Probes

- A probe looks and returns a `Verdict`. It never changes anything: not the subject, not `oughts/`, not `.oughta/`.
- Return `Verdict.Unknown("reason")` only when the probe really couldn't tell (sensor offline, network down, tool missing), never to avoid failing.
- Check every part of the intent, with the same numbers and limits: not weaker, not stricter.
- Default timeout 60000 ms; set another with `.probe(fn, timeout_in_ms = N)`.
- When several probes need the same slow result (a crawl, a test suite run), declare it once as a `SharedFixture` in `.oughta/shared/` and get it with `ctx.use_shared_fixture(FIXTURE)`: `oughta` makes it once per run, when a probe first asks (`oughta help contract`).

## Drill probes

- A drill probe takes `param`, and `ctx` only if it needs it, and returns a `Verdict`. `oughta drill` calls it once per case with the case's input; `cases` is a list of `(input, expected kind)`. Write `Verdict.Fail("text")` instead of `Verdict.Fail` to also require that text in the reason: a sample that fails for another reason, such as a typo in it, is then a mismatch instead of a pass.
- It must exercise the same decision logic as the real probe: put that logic in a helper both call, as `judge` above.
- It covers only the Starlark it calls. When code the probe runs decides the verdict (a script, tests in the rig folder, a checker), show that code can fail too: a red run against a stub, or, for a requirement that already holds, a run on a temporary broken copy (`oughta help cookbook/meta_ought`).
- Use only `param`: drill probes see no store, no previous reading and no shared fixture. Don't run commands or read the time in them.
- A rig without a drill probe gets a real reading from `oughta drill`, under a fixed 5-second limit. A slow, manual or location-bound probe then fails in CI: give such rigs a drill probe.

## Choosing the check

Check at the level that can prove the intent. A text search where structure matters passes code that breaks the rule and fails code that keeps it.

- **Files:** list them with `ctx.list_files` and read them with `ctx.read_file`; parse YAML with `yaml.decode`, CSV with `csv.decode` and JSON with `json.decode`.
- **Command output:** ask for structured output (`--format json`, `--json`) and parse it with `json.decode`, instead of searching the text.
- **Architecture and code shape** ("handlers never call the database", "every public function has a doc comment"): check the syntax tree. Use the language's own parser first: for Python, a script in the rig folder that walks the code with the standard `ast` module; for Rust, `syn` in a checker crate (`oughta help cookbook/rust_code`). Otherwise use a tool such as ast-grep or tree-sitter, pinned inside the boundary. A substring search over the source text is not a structural check: it misses aliases and calls split over lines, and matches comments and strings.
- **Behavior:** drive the real program on sample data kept in the rig folder, and check what it does, not what its code looks like. For a service that keeps running, such as an HTTP server, a driver script starts it, sends the requests and stops it: `oughta help cookbook/service`.
- **Edge cases:** empty input, the exact limit and one past it, a missing file, non-ASCII text.

A syntax-tree check with ast-grep (PyPI `ast-grep-cli`), pinned by a `uv.lock` in `.oughta/shared/`, which works on Windows too. Its drill cases give `judge` lists of matches:

```python
def judge(matches: list) -> Verdict:
    if matches:
        m = matches[0]
        return Verdict.Fail("%s:%d calls the database: %s" % (m["file"], m["range"]["start"]["line"] + 1, m["text"]))
    return Verdict.Pass

def probe(ctx: ProbeContext) -> Verdict:
    r = ctx.run_command(["uv", "run", "--project", ".oughta/shared", "--locked", "ast-grep", "run", "--lang", "python",
                         "--pattern", "db.$METHOD($$$ARGS)", "--json=compact", "src/handlers"])
    if not r.is_ok:
        return Verdict.Unknown(r.error.message)
    out = r.value.standard_output.strip()
    if not out.startswith("["):
        return Verdict.Unknown("ast-grep gave no JSON: " + r.value.standard_error.strip()[:200])
    return judge(json.decode(out))
```

### Judging with a model

Some intents code can't judge: tone, wording, whether the docs match what the program does. A probe can ask another model or agent through a command: any command that takes a prompt and prints an answer. `oughta` doesn't require checks to be deterministic: it calls no AI model itself, and Starlark is deterministic, but a rig may run any command. To judge well:

- Keep the prompt or rubric in a file in the rig folder, so editing it is drift. Pass the prompt as `standard_input`: an argument has a length limit, and on Windows a script can't take its line breaks.
- Take the command from a parameter with no default, such as `JUDGE`, and return `Verdict.Unknown` saying to set it while it's unset, so the rig names no judge of its own.
- Name the model exactly (`claude-opus-5-5`), never an alias that can point at another model later.
- Ask for a fixed answer format, such as a last line `PASS` or `FAIL: reason`, and read only that.
- Return `Verdict.Unknown` when the answer isn't clear (not in the format) or the model is unavailable (command missing, a non-zero exit code, no answer in time).
- Read the answer in a helper the drill probe calls with the model's answer as `param`, with cases for both verdicts and for an unclear answer.
- Mind cost and flaky answers: each reading is a model call, so give the ought a cue that fires when the subject changes, not on every run; make the rubric concrete enough that the same text gets the same answer.

Worked example: `oughta help cookbook/model_judge`.

## When something fails

`oughta help triage`.
