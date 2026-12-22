# Upgrading oughta

What to change in a project after upgrading `oughta`. Read it after every upgrade.

Before 1.0, `oughta` keeps no backwards compatibility: it has no aliases, fallbacks or migrations for names, formats or files an older `oughta` wrote. What changed is an error with a fix, or is replaced by the next `oughta lock`. Each release with breaking changes has a section below, newest first. Coming from several releases back, follow every section in between, oldest first.

## 0.3.0

The spec field `when` is now `checked`, and its hash `when_hash` is now `checked_hash`. The lock format changed to format version 2, whose version field is `format_version` instead of `version`, and audit logs now start with `format_version: 1`.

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

   `oughta lock` (step 6) runs the drill cases of every rig you change here.
5. **Run `oughta init`** to bring the workflow and the `AGENTS.md` section up to date. A workflow without `OUGHTA_VERSION`, from an older `oughta`, no longer gets a warning when CI runs another version: `oughta init` replaces it.
6. **Run `oughta lock`.** Until then, `run`, `drill`, `status` and `history` stop with E0504: the lock is from an older `oughta`. `oughta lock` ignores the old entries and locks every ought anew, so its summary lists every ought as added. That isn't a requirement change: don't relay it as one.
7. **Run `oughta status`.** Every ought should be `OK`. Readings an older `oughta` stored in `.oughta/rigs/*/state/` aren't read: no ought has a verdict until it's read again (`oughta run`), each store starts empty, and `oughta history` skips the older lines with a warning. To drop them, delete the `state/` folders; they're git-ignored.
