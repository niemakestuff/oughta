# Upgrading oughta

What to change in a project after upgrading `oughta`. Read it after every upgrade.

Before 1.0, `oughta` keeps no backwards compatibility: it has no aliases, fallbacks or migrations for names, formats or files an older `oughta` wrote. What changed is an error with a fix, or is replaced by the next `oughta lock`. Each release with breaking changes has a section below, newest first. Coming from several releases back, follow every section in between, oldest first.

## 0.3.0

The spec field `when` is now `checked`, and its hash `when_hash` is now `checked_hash`. The lock format changed to format version 2, whose version field is `format_version` instead of `version`, and audit logs now start with `format_version: 1`. `ctx.run_command_as_verdict` is gone, and the JSON of `oughta run` and `oughta drill` lost the fields `exit_code` and `drill`. The file runs and `oughta lock` hold, `.oughta/run.lock`, is now `.oughta/run.guard`, and the file a run holds while it reads an ought, `state/.lock`, is now `state/.guard`.

1. **Rename the field in the spec.** In every `*.yaml` file under `oughts/`, rename each key `when:` to `checked:`. Change only keys: prose that uses the word "when" stays. Keys start a line, after spaces, so this replaces them and nothing else:

   ```text
   find oughts -name '*.yaml' -exec sed -i -E 's/^([[:space:]]*)when:/\1checked:/' {} +
   ```

   A key inside a flow mapping (`{ intent: …, when: … }`) needs a hand edit. Until every key is renamed, each command stops at the first one left with E0303: `` `when` is not a field``.
2. **Update the audit logs.** In every `*.yaml` file directly in `.oughta/audits/`, add the line `format_version: 1` at the top and rename each key `when_hash:` to `checked_hash:`. Change nothing else: audit logs are otherwise never edited. Until then, every command that reads them stops with E0610: the log has no `format_version`.

   ```text
   sed -i -E -e '1i format_version: 1' -e 's/^([[:space:]]*)when_hash:/\1checked_hash:/' .oughta/audits/*.yaml
   ```
3. **Check names.** `checked` is now a field: an ought named `checked` (a key with a map value) is E0305, and a file or directory named `checked` or `checked.yaml` is E0311; rename it. An ought named `when` is now an ordinary name.
4. **Update what reads the field or oughta's output.** A rig, script or doc that reads `when` from a spec file, or from `oughta`'s output, reads `checked` now:
   - `oughta status --format json`: the field `when` is `checked`.
   - `oughta status -v`: the line `when: TEXT` is `checked: TEXT`.
   - `oughta lock`'s summary: `NAME: INTENT (checked: TEXT)`, and the line `Intent or checked changed, rig unchanged: NAMES`.
   - `STALE` details: `checked changed` and `intent and checked changed`.
   - The lock, the state files and audit logs have `checked_hash` instead of `when_hash`.
   - The lock's first line is `format_version: 2` instead of `version: 1`.
   - `store.json` holds the stored value as `stored_value` instead of `value`.
   - `oughta history --stats --format json`: `max_probe_ms` is `maximum_probe_ms`.
   - `oughta run --format json` and `oughta drill --format json` have no `exit_code`: use the exit code of the process, which is the same.
   - A drilled row of `oughta drill --format json` has no `drill` field: it's `DRILL PASS` when `mismatches` is empty, `DRILL FAIL` when it isn't, and `ERROR` when the row has `reason` instead of `mismatches`.

   `oughta lock` (step 7) runs the drill cases of every rig you change here.
5. **Replace `ctx.run_command_as_verdict`.** A rig that calls it is now `BROKEN`: no context member judges for the rig. Turn the `Result` of `ctx.run_command` into a verdict in the rig instead. When several rigs need the same judgment, put it in a file in `.oughta/shared/` and load it from each, for example `load("shared:verdicts.star", "run_as_verdict")`. This function judges a command as `run_command_as_verdict` did:

   ```python
   def run_as_verdict(ctx: Context, arguments: list[str], timeout_in_ms: int | None = None) -> Verdict:
       result = ctx.run_command(arguments, timeout_in_ms = timeout_in_ms)
       if not result.is_ok:
           return Verdict.Unknown(result.error.message)
       out = result.value
       if out.exit_code == 0:
           return Verdict.Pass
       text = out.standard_output + "\n" + out.standard_error
       lines = [line for line in text.splitlines() if line.strip() != ""]
       if len(lines) == 0:
           return Verdict.Fail("exit code %d" % out.exit_code)
       return Verdict.Fail("exit code %d:\n%s" % (out.exit_code, "\n".join(lines[-20:])))
   ```

   Replace each `ctx.run_command_as_verdict(ARGUMENTS)` with `run_as_verdict(ctx, ARGUMENTS)`, keeping any `timeout_in_ms`.
6. **Run `oughta init`** to bring the workflow and the `AGENTS.md` section up to date, and to add `run.guard` to `.oughta/.gitignore`. The old `.oughta/run.lock` and `.oughta/rigs/*/state/.lock` files aren't used anymore: delete them, and the `run.lock` line in `.oughta/.gitignore`. A workflow without `OUGHTA_VERSION`, from an older `oughta`, no longer gets a warning when CI runs another version: `oughta init` replaces it.
7. **Run `oughta lock`.** Until then, `run`, `drill`, `status` and `history` stop with E0504: the lock is from an older `oughta`. `oughta lock` ignores the old entries and locks every ought anew, and its summary says there are no requirement changes to relay: locking anew isn't one.
8. **Run `oughta status`.** Every ought should be `OK`. Readings an older `oughta` stored in `.oughta/rigs/*/state/` aren't read: no ought has a verdict until it's read again (`oughta run`), each store starts empty, and `oughta history` skips the older lines with a warning. To drop them, delete the `state/` folders; they're git-ignored.

## 0.2.0

Cues and probes have their own context types, `ctx.create_ctx_for_rig` is now `ctx.create_context_for_rig`, and only `Verdict.Fail` and `Verdict.Unknown` are called. A rig that doesn't follow these is `BROKEN`, and `oughta status` says why.

1. **Type each function's context by its role.** In every `rig.star` under `.oughta/rigs/` and every `.star` file in `.oughta/shared/`, type a cue's `ctx` as `CueContext` and a probe's or drill probe's as `ProbeContext`, with the store's type where there was one (`Context[str]` becomes `CueContext[str]`). A helper that both call keeps `Context`. Until then, a cue or probe typed with `Context` makes its ought `BROKEN`, saying the type to use.
2. **Rename `ctx.create_ctx_for_rig`** to `ctx.create_context_for_rig`; it takes the same arguments.
3. **Call only `Verdict.Fail` and `Verdict.Unknown`.** Calling a verdict, a kind read from `.kind`, `Verdict.Pass` or `Verdict.Error` makes the ought `BROKEN`: return `Verdict.Pass` without calling it, and compare kinds without calling them (`v.kind == Verdict.Fail`).
4. **Run `oughta lock`.** The rigs you changed have drifted; locking them runs their drill cases.
5. **Run `oughta status`.** Every ought should be `OK`.
