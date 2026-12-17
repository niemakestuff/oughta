# Rigs and shared

A rig is everything a concrete ought's cue and probe need, in one folder: `.oughta/rigs/<name>/`, where `<name>` is the ought's name.

```text
.oughta/
├── rigs/
│   └── backups_fresh/
│       ├── rig.star        # main() and the cue, probe and drill probe
│       ├── lib/parse.star  # helpers, loaded with load("lib/parse.star", "parse")
│       ├── fixtures/       # sample data for drill cases
│       └── state/          # git-ignored, written only by oughta
└── shared/
    └── git/diff.star       # loaded with load("shared:git/diff.star", "changed_files")
```

- **`rig.star`** is always the rig's Starlark file. Its `main()` returns a `Rig` naming the functions: `Rig().cue(f).probe(g).drill_probe(h, cases = [...])`.
- **Helpers and fixtures** live in the rig folder. `load()` paths start at the rig folder; `..` and absolute paths aren't allowed.
- **`.oughta/shared/`** holds helpers several rigs use. It's hashed into every rig, so editing anything in it makes every rig `MODIFIED`. Keep it small and stable; prefer self-contained rigs.
- **Another rig** can be loaded by ought name: `load("rig:backups_fresh", "judge")`. Its folder becomes part of the loading rig's hash. Meta-oughts use this.
- **`state/`** holds the rig's readings (`last.json`, `last.output`, `history.jsonl`) and its store (`store.json`, one value kept between readings). It's git-ignored, local to each machine, never hashed, and safe to delete: the ought then has no previous verdict until it's read again.

## Ownership

Rigs are written by agents and committed. Humans read them but don't edit them: to change what a rig does, change the ought and have an agent rebuild the rig. A hand edit shows up as `MODIFIED` and fails every run until re-locked.

`oughta` is the only thing that runs rigs. Native test tools must not pick up `.oughta/`; most skip hidden folders already.

More: `oughta help rig`, `oughta help contract`.
