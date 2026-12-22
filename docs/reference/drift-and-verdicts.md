# Drift, verdicts and exit codes

## Drift

Every concrete ought gets a drift status before anything runs, by comparing the spec, the lock and the rig on disk. Abstract oughts have no drift.

| Drift | Condition | Needed action |
|---|---|---|
| `OK` | All hashes match | None |
| `WIP` | The ought or one of its ancestors has `wip: true` | None yet. If it still has a lock entry, `oughta lock` removes it (rig and state kept). Remove `wip` when the intent is ready |
| `MISSING` | In spec, not in lock | Build the rig, then `oughta lock` |
| `STALE` | `intent_hash` and/or `checked_hash` differs | Rebuild what changed: the probe for intent, the cue for `checked` |
| `MODIFIED` | `rig_hash` differs (spec same) | Review, then `oughta lock` to accept |
| `BROKEN` | The rig folder exists but `rig.star` is missing or invalid, the rig folder's name differs from the ought's in letter case, or the ought is locked and has no rig folder | Fix the rig |
| `ORPHAN` | A lock entry or rig folder whose name isn't a concrete ought in the spec | `oughta lock` (with no targets) removes the lock entry and rig folder (state included); with no `oughts/` folder it keeps the rig folders |

**Invalid** (`BROKEN`) means: a parse or type error, nesting deeper than 100 levels, an expression chaining more than 1000 operators, loading the rig or calling `main()` taking over 5 seconds, an invalid `main()`, a bad parameter name, invalid drill cases, a load loop, a load outside the hashed set or of a name that isn't a concrete ought, mismatched store types, an injected parameter not typed `str`, `rig.star` matched by a `.gitignore`, or a symlink in the hashed set.

**A rig folder** is a folder in `.oughta/rigs/` holding at least one file the rig hash includes (one not ignored by a `.gitignore`). A folder holding only ignored files, such as the `state/` git leaves behind after a pull deletes or renames an ought, or nothing, isn't one, as on a fresh clone: it's no `ORPHAN`, and an ought with only such a folder is `MISSING`, or `BROKEN` if locked.

**Precedence.** When several conditions hold, the first of these is reported: `WIP`, `BROKEN`, `MISSING`, `STALE`, `MODIFIED`.

**`STALE` says what changed:** "intent changed", "checked changed", or "intent and checked changed". `oughta status` turns it into `needs`: `probe` for intent, `cue` for `checked`. A `MISSING` ought needs `probe`, plus `cue` unless `checked` is `always`.

**WIP oughts** are never read, not even with `--skip-cue` or `--drift`, and never get `needs`. They don't count toward the exit code, except a WIP ought that still has a lock entry: it counts as not passing until `oughta lock` removes the entry. `status` shows `WIP`, `WIP (via PARENT)` under a flagged ancestor, `WIP (still locked: run oughta lock)`, and both as `WIP (via PARENT; still locked: run oughta lock)`.

**Renames** aren't detected: a renamed ought is `MISSING` under its new name and `ORPHAN` under its old one. Rename the rig folder with the key, then run `oughta lock`. While an ought has no rig folder (`MISSING`, or `BROKEN` if locked), or while `oughts/` doesn't exist, `oughta lock` doesn't delete orphan folders. A renamed WIP ought isn't `MISSING`, so renaming a WIP ought and running `oughta lock` deletes its old rig folder: rename the folder too.

**Policy.** Only `OK` oughts are read by default. Others are reported with their drift and the command to read them anyway: under each `STALE` or `MODIFIED` row, and once after the summary for `MISSING` oughts that have a rig folder. `oughta run --drift` and `oughta drill --drift` accept `MISSING`, `STALE` and `MODIFIED`; `WIP`, `BROKEN` and `ORPHAN` are rejected. An ought read that way doesn't count even when it passes: when one shows `PASS` (`DRILL PASS` for drill), the last line says so, with what to do: `A PASS with drift doesn't count until locked: review the rig, then: oughta lock NAME`.

## Verdicts

A reading's result:

| Verdict | From |
|---|---|
| `PASS` | The probe returned `Verdict.Pass` |
| `FAIL` | The probe returned `Verdict.Fail(reason)` |
| `UNKNOWN` | The probe returned `Verdict.Unknown(reason)`: it couldn't tell |
| `ERROR` | A runtime error, `fail()`, a timeout, a wrong return type, a missing required environment variable, or the boundary modified during the run. Also from a cue that errored. Can't be returned |

- **`SKIPPED`** isn't a verdict: the cue said not now. The ought shows its previous verdict, if that was read under the current hashes, with its age.
- **Drill results:** `DRILL PASS` (every case got its expected kind, and the text it expects in the reason) or `DRILL FAIL` (a case didn't; the output lists it), or `ERROR` if the drill couldn't run. Never stored. A rig without a drill probe gets a real, stored reading from `oughta drill` instead, shown as a normal verdict.
- **Abstract oughts** get a derived verdict: the worst (`FAIL`, then `ERROR`, then `UNKNOWN`, then `PASS`) of the concrete oughts under them that count. A drifted or never-read descendant, or a WIP one still in the lock, counts as `UNKNOWN`. With none that count, the derived verdict is `WIP`. An `UNKNOWN` one says why: how many concrete oughts under it are not locked yet, changed since lock, broken, WIP still locked, not read yet or `UNKNOWN`, as in `? UNKNOWN  billing  2 oughts not locked yet, 1 not read yet`. Derived verdicts never affect the exit code.
- **Previous verdict:** the last reading counts only while its intent, checked and rig hashes match those computed now. Otherwise the ought has no previous verdict.

## Exit codes

`oughta run` and `oughta drill`: **exit 0 if everything that counts is `PASS` or `DRILL PASS`; otherwise 1.** The same locally and in CI.

What counts, for each selected concrete ought:
- A fresh verdict or drill result.
- `SKIPPED` counts as the previous verdict. With no previous verdict, it counts as not passing: run `oughta run NAME --skip-cue`.
- Drift (`MISSING`, `STALE`, `MODIFIED`, `BROKEN`) counts as not passing, even when read with `--drift`. So does a WIP ought with a lock entry. `ORPHAN` counts only when no targets are given.

With nothing that counts, the exit is 0 and the output says `nothing checked`, unless targets were given: then it's 1.

| Exit | Meaning |
|---|---|
| 0 | Everything that counts is `PASS` or `DRILL PASS` |
| 1 | Anything else: drift, `FAIL`, `ERROR`, `UNKNOWN`, `DRILL FAIL`, or a skipped ought whose previous verdict isn't `PASS` |
| 2 | An error, any code but E0703 and E0704: usage, spec, lock or audit-log errors (bad YAML, duplicate names, no project root, target matches nothing, `oughta lock` while runs are in progress), a file `oughta` can't read or write, state that isn't git-ignored, or a stuck rig |
| 3 | `oughta` crashed: a bug in `oughta` (E0704), never an answer about your project |
| 130 | Interrupted; nothing half-written is kept |

The other commands: `oughta lock` locks every target it can, refuses the rest with the reason, and exits 1 if any was refused. `status`, `history`, `help` and `init` exit 0 unless there's an error (2). Any command exits 3 if `oughta` crashes. A command whose output is closed early, as `oughta run | head` closes it, stops writing and exits with the code it would have had.

Installed with npm, `oughta` runs through a small launcher. When the launcher can't start `oughta` (no prebuilt binary for the system, the platform package missing, or the binary failing to start), it exits 2 with a message. Otherwise it exits with `oughta`'s exit code, or 128 plus the signal's number when a signal ends `oughta`.
