# Lock format

The lock is `.oughta/oughta.lock`: YAML, written only by `oughta lock`, committed. Never edit it by hand.

```yaml
format_version: 2
oughts:
  only_a_to_b:
    intent_hash: "sha256:9c1e…"
    checked_hash: "sha256:4b7d…"
    rig_hash: "sha256:e02a…"
```

- `format_version`: the version of the lock format and the rig contract.
- `oughts`: one entry per locked concrete ought, by name. Abstract oughts have no entries; WIP oughts get none, and an entry left from before is removed by `oughta lock`.
- `intent_hash`, `checked_hash`: SHA-256 of the normalized prose (trimmed, internal whitespace collapsed).
- `rig_hash`: one SHA-256 over the paths and contents of the hashed files.

The lock holds only hashes: no paths, settings or timestamps.

## `rig_hash`

- **Files, in this order:** `.oughta/shared/`, then the rig folder, then the folders of every rig it loads directly or indirectly (each once, in ought-name order). Each group is sorted by path. Paths are relative to `.oughta/`, with `/` separators.
- **Ignored files are skipped**, using only the project's own `.gitignore` files from the project root down. Files above the project root, global excludes, `.git/info/exclude` and the git index are never consulted: a file git tracks is skipped too when a project `.gitignore` matches it.
- **Line endings** are normalized to LF before hashing.
- **A symlink** in the set (on Windows, a junction too), or a rig folder or `shared/` that is itself one, makes the ought `BROKEN`. A cloud file kept by a sync app such as OneDrive isn't a link: it hashes like any file.
- Editing, adding, deleting or renaming any file in the set changes the hash.

## Writing

- Oughts are sorted by name, fields in a fixed order, one per line, no timestamps, so locks merge cleanly where possible and moving an ought in the spec never rewrites the lock.
- A name is written in double quotes when it starts with a digit or is `true`, `false` or `null`, so YAML reads it as text: unquoted, `1`, `01` and `0x1` would all be the number 1. A lock with such a name unquoted reads as before.
- `oughta lock` takes `.oughta/run.guard` exclusively. If runs are in progress, it exits 2: retry when they finish.

## Reading

- Merge-conflict markers, unknown fields, an entry whose name isn't an ought name (lowercase letters, digits and `_`) or a malformed hash: exit 2. Resolve the conflict, then run `oughta lock`.
- A lock with a newer `format_version` than this `oughta` supports is refused: upgrade `oughta`.
- A lock with an older format version is never read (E0504), and so is one that names it `version`, as locks did before 0.3.0: run `oughta lock`. It ignores the old entries, locks every ought anew, and says the lock was from an older `oughta`. `oughta init` isn't stopped by it. Before 1.0, `oughta` reads no format an older version wrote (`oughta help upgrade`).
- A missing lock is an empty lock: every concrete ought is `MISSING`. A lock that is a link whose target is gone is an error (E0104), not a missing lock.
