# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

- [seen 2] Windows' minimal environment lacks `LOCALAPPDATA` and `APPDATA`, so the `py` launcher (and gpg, issue #6) print warnings on stderr or fail under `run_command` (also issue #6); the agent found the cause only in `-v` output. Say so where rigs run tools (`help rig`, `contract`), or pass those two by default. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] Documented, missed: declaring an environment variable as a probe parameter (`contract`, Environment variables). The agent read `contract` looking for a way to add variables to `run_command` and found no example; show one next to `run_command`. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] `oughta help search -I` fails as an unknown flag: a term starting with `-` should be searchable, or the error should say to use `--`. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] `oughta help search` matches code-fence lines (```python), which floods results for language names: skip fence lines, or match prose only. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] During the cycle, `oughta run` exits 1 on a drifting ought, as documented, but the output doesn't say that's expected: a one-line note in the drill or run output while the ought isn't locked. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 3] A cookbook recipe for the most common small-project rig: run a CLI on a list of inputs and check exit code, stdout and stderr, with `probe` building rows and one `judge(rows)` shared with the drill probe. (feedback farm: Python library, sonnet, oughta main after 0.2.3) Also: a judge loaded from `.oughta/shared/` and shared by several rigs' probes and drill probes isn't shown anywhere (feedback farm: Rust CLI, haiku, oughta main after 0.2.3) Also: driving a script on temporary sample data: who makes the temp folder, a helper reporting key=value facts so the decision stays in Starlark, which `bash` runs on Windows (Git Bash or WSL's), given "don't rely on a shell" (feedback farm: bash backup script, opus, oughta main after 0.2.3)
- [seen 4] Documented, missed: pinning. The rigs run `python` from PATH with no pinned version, though the agent read `help rig` first; nothing at lock or drill time points back to the pinning rule. (feedback farm: Python library, sonnet, oughta main after 0.2.3) Also: a Rust project with no `rust-toolchain.toml`, after reading `cookbook/rust_code` three times (feedback farm: Rust CLI, haiku, oughta main after 0.2.3) Also: a Node service running `node` from PATH with no version pin (feedback farm: Node service, sonnet, oughta main after 0.2.3) Also: a bash script's rigs run `bash` and `tar` from PATH (feedback farm: bash backup script, opus, oughta main after 0.2.3)
- [seen 1] Documented, missed: a reason inside an intent ("rejected because they have no fixed length") instead of a comment above it; `help spec` says so, but the agent wrote the spec before reaching that part. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] An unquoted intent containing ": " gives E0301 "mapping values are not allowed" with a line but no hint: say to fold it with `>` or quote it (feedback farm: Rust CLI, haiku, oughta main after 0.2.3)
- [seen 1] `cookbook/rust_code` wires `tests/rigs.rs` for library crates only: show a binary crate's tests reaching the binary with `env!("CARGO_BIN_EXE_<name>")` (feedback farm: Rust CLI, haiku, oughta main after 0.2.3)
- [seen 1] The red step proves a rig can fail, not that each of its tests can: a rig whose tests mostly fail on the stub still hides one that passes on it. Ask for each named test to fail on the stub (feedback farm: Rust CLI, haiku, oughta main after 0.2.3)
- [seen 2] Documented, missed: running the test target once through a shared fixture; every Rust rig ran its own `cargo test` though the agent read `cookbook/rust_code` and `cookbook/native_tests` (also issue #6) (feedback farm: Rust CLI, haiku, oughta main after 0.2.3)
- [seen 3] Every ought was `checked: always`, so slow native-test rigs run on every run with no cue (also the Python library round): agents skip cues, maybe because each one repeats the same fingerprint code (issue #6) (feedback farm: Rust CLI, haiku, oughta main after 0.2.3) Also: an agent that did write file-change cues found each was 10 lines of boilerplate and asked for a recipe that uses `ctx.read_file` and the store, not git (feedback farm: Node service, sonnet, oughta main after 0.2.3)
- [seen 3] No way to turn a date from a file into a day number or weekday, though `help spec` and `cookbook/manual_check` use "restocked at most 14 days ago" as their examples: the agent wrote a 50-line calendar conversion in `shared/`. A built-in date parser, or a tested helper in the cookbook (feedback farm: household chores, opus, oughta main after 0.2.3) Also: another days-from-civil helper in `shared/`; `help search days` found no recipe (feedback farm: GDPR compliance, haiku, oughta main after 0.2.3) Also: working days and 14-day sprints, a third hand-written days-from-civil (feedback farm: team working agreements, sonnet, oughta main after 0.2.3)
- [seen 2] Starlark's `%` takes no width or padding (`%02d` errors with "Unsupported format character: '0'"), and `help rig`'s list of Python habits that are errors doesn't say so; `help search` finds nothing for the message either (feedback farm: household chores, opus, oughta main after 0.2.3) Also: `%04d` (feedback farm: team working agreements, sonnet, oughta main after 0.2.3)
- [seen 1] Documented, missed: `load("shared:...")`. The agent tried `load("../../shared/judge.star")` and learned the prefix only from E0205's text; `contract` and `guide/rigs-and-shared` show it, `help rig` (which it read) doesn't (feedback farm: Node service, sonnet, oughta main after 0.2.3)
- [seen 2] Editing `.oughta/shared/` makes every rig MODIFIED (deliberate, documented): agents keep running into it once they share a helper (also issue #6) (feedback farm: Node service, sonnet, oughta main after 0.2.3)
- [seen 1] Red-step pitfall: a probe that turns a crash of the subject into UNKNOWN makes the red step read "can't tell" instead of FAIL; `help rig`'s cycle could say the red run must FAIL, not be UNKNOWN (feedback farm: Node service, sonnet, oughta main after 0.2.3)
- [seen 1] A tuple type can't be written `tuple[str, str]` (E0205: "`tuple[]` is implemented only for `tuple[T, ...]`"), only `(str, str)`; `contract`'s Rig language section doesn't say how, and the error doesn't suggest it (feedback farm: bash backup script, opus, oughta main after 0.2.3)
- [seen 1] A `record` can't be changed after it's made ("Operation `.exit=` not supported on type `record`"); `contract` doesn't say so next to its record examples (feedback farm: bash backup script, opus, oughta main after 0.2.3)
- [seen 1] A rig can't list a folder's files: the agent fell back to `git ls-files` through `run_command`; say how in `contract` or a recipe, or add a listing call (feedback farm: team working agreements, sonnet, oughta main after 0.2.3)
- [seen 1] A failing drill case is named by its number only ("case 7: expected Pass, got Fail"): show its input, or a preview, so the agent edits the right one (feedback farm: team working agreements, sonnet, oughta main after 0.2.3)
- [seen 1] `help agents` doesn't mention `oughta init`'s `--agents-md` and `--ci-setup`, which agents need because init otherwise asks on a terminal (feedback farm: team working agreements, sonnet, oughta main after 0.2.3)
- Suspected root cause: `help rig`'s list of "Python habits that are errors" is incomplete, so each Starlark difference costs a failed run (`%02d`, `tuple[...]`, changing a record). Explains those three items; a fuller list, or hints in the error messages themselves, fixes them together.
- Suspected root cause: agents skip the rig-quality steps nothing in the cycle checks (pinning, cues, one test run per target). `lock` and `drill` pass without them, so the docs that ask for them are read once and forgotten; a check or a line in `drill`/`lock` output at that moment would catch it. Explains the pinning, `checked: always` and shared-fixture items.

## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
