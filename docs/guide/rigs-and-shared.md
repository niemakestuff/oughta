# Rigs and shared

A rig is everything a concrete ought's cue and probe need, in one folder: `.oughta/rigs/<name>/`, where `<name>` is the ought's name.

```text
.oughta/
├── .gitignore              # written by oughta init: keeps state/ and run.lock out of git
├── oughta.lock             # the lock, written only by oughta lock, committed
├── run.lock                # git-ignored: held shared by runs, exclusively by oughta lock
├── rigs/
│   └── backups_fresh/
│       ├── rig.star        # main() and the cue, probe and drill probe
│       ├── lib/parse.star  # helpers, loaded with load("lib/parse.star", "parse")
│       ├── samples/        # sample data for drill cases
│       └── state/          # git-ignored, written only by oughta
├── audits/                 # one log per audit, committed, append-only (oughta help audit)
│   └── 20261217T084700Z-k3f9.yaml
└── shared/
    ├── git/diff.star       # loaded with load("shared:git/diff.star", "changed_files")
    └── rust/               # optional: a crate for compiled checks (oughta help cookbook/rust_code)
```

- **`rig.star`** is always the rig's Starlark file. Its `main()` returns a `Rig` naming the functions: `Rig().set_cue(f).set_probe(g).set_drill_probe(h, cases = [...])`.
- **Helpers and sample data** live in the rig folder. `load()` paths start at the rig folder; `..` and absolute paths aren't allowed.
- **`.oughta/shared/`** holds helpers several rigs use. It's hashed into every rig, so editing anything in it makes every rig `MODIFIED`. Keep it small and stable; prefer self-contained rigs.
- **Another rig** can be loaded by ought name: `load("rig:backups_fresh", "judge")`. Its folder becomes part of the loading rig's hash. Meta-oughts use this.
- **`state/`** holds the rig's readings (`last.json`, `last.output`, `history.jsonl`) and its store (`store.json`, one value kept between readings). It's git-ignored, local to each machine, never hashed, and safe to delete: the ought then has no previous verdict until it's read again. A folder holding only `state/`, as git leaves one after a pull deletes or renames an ought, isn't a rig folder.

## Ownership

Rigs are written by agents and committed. Humans read them but don't edit them: to change what a rig does, change the ought and have an agent rebuild the rig. A hand edit shows up as `MODIFIED` and fails every run until re-locked.

`oughta` is the only thing that runs rigs: a native test tool that picked up `.oughta/` would ignore cues and record no readings. Most skip it already: Go's `./...` and pytest skip hidden folders, and Cargo only looks in its own folders (`src/`, `tests/`, `examples/`, `benches/`). If one doesn't, add an ignore rule for `.oughta/` to that tool's config.

More: `oughta help rig`, `oughta help contract`.
