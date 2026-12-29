# Drift and locking

The lock, `.oughta/oughta.lock`, links each concrete ought to its rig with three hashes: the intent, `checked`, and the rig's files. Drift is how the lock compares to the spec and the rigs now.

| Drift | Meaning |
|---|---|
| `OK` | All hashes match. |
| `WIP` | The ought, or an ought above it, has `wip: true`. |
| `MISSING` | In the spec, not in the lock. |
| `STALE` | The intent or `checked` changed since the lock. |
| `MODIFIED` | The rig changed since the lock; the spec didn't. |
| `BROKEN` | The rig is missing or invalid. |
| `ORPHAN` | A lock entry or rig folder with no concrete ought of that name. A folder holding only ignored files other than `rig.star`, such as `state/`, isn't a rig folder. |

Only `OK` oughts are read by default. Every other drift is reported, not run, and counts as not passing, so `oughta run` exits 1 until it's resolved. `--drift MISSING,STALE,MODIFIED` reads drifted oughts anyway, for the red step, but still exits 1, even when they pass: a `PASS` with drift doesn't count until the ought is locked, and the output's last line says so.

## Locking

`oughta lock` makes the lock match the spec and rigs. Before recording an ought, it runs the rig's drill cases and refuses on any mismatch; it refuses `BROKEN` oughts and oughts with no rig. It removes the entries of WIP oughts, and with no targets, orphans; it keeps orphan rig folders while `oughts/` doesn't exist, so their history isn't lost.

Locking means "this rig matches this intent", not "it passes". It ends with the requirement changes (added, changed, deactivated, renamed, removed, "rig changed, intent unchanged", "intent or checked changed, rig unchanged"), which the agent relays to the human. An ought whose key and rig folder were renamed together, with its intent and `checked` unchanged, is listed as renamed, `OLD to NEW`, not as one ought removed and another added. After an upgrade that changed the lock format, it says there are no requirement changes to relay: every ought was locked anew.

When an intent names a doc of the project by its path (`README.md`, `docs/api.md`: a `.md`, `.rst` or `.txt` file) and the rig never reads it, `oughta lock` adds a note under the ought: an ought about what a file says reads that file, or the file can go wrong while the ought still passes. An ought the targets select and already locked as it is gets `= already locked: NAME` with its notes, after the other lines; with no targets, it gets nothing. A note never changes what is locked or the exit code.

```text
✓ locked: readme_total
  note: the intent names README.md, but the rig never reads it. An ought about what a file says reads that file (`oughta help agents`, "The spec is the source of truth").
```

Locked again by name, with nothing changed:

```text
Nothing to lock: the lock already matches.
= already locked: readme_total
  note: the intent names README.md, but the rig never reads it. An ought about what a file says reads that file (`oughta help agents`, "The spec is the source of truth").
```

## Why

A rig that drifted from its ought is never trusted silently. Changing an intent, its `checked` or a rig is always visible: as drift until locked, and in the lock summary when locked.

- Reformatting prose doesn't cause drift: hashes are over normalized text.
- Toggling `wip` doesn't make an ought `STALE`.
- Moving an ought to another file or directory changes nothing; renaming it is a new name plus an orphan (rename the rig folder too, then `oughta lock`).

More: `oughta help reference/drift-and-verdicts`, `oughta help reference/lock-format`.
