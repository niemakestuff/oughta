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
- [seen 1] A cookbook recipe for the most common small-project rig: run a CLI on a list of inputs and check exit code, stdout and stderr, with `probe` building rows and one `judge(rows)` shared with the drill probe. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] Documented, missed: pinning. The rigs run `python` from PATH with no pinned version, though the agent read `help rig` first; nothing at lock or drill time points back to the pinning rule. (feedback farm: Python library, sonnet, oughta main after 0.2.3)
- [seen 1] Documented, missed: a reason inside an intent ("rejected because they have no fixed length") instead of a comment above it; `help spec` says so, but the agent wrote the spec before reaching that part. (feedback farm: Python library, sonnet, oughta main after 0.2.3)

## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
