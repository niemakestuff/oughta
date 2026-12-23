# Rigs and shared

A rig is everything a concrete ought's cue and probe need, in one folder: `.oughta/rigs/<name>/`, where `<name>` is the ought's name.

```text
.oughta/
├── .gitignore              # written by oughta init: keeps state/ and run.guard out of git
├── oughta.lock             # the lock, written only by oughta lock, committed
├── run.guard               # git-ignored: held shared by runs, exclusively by oughta lock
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

- **`rig.star`** is always the rig's Starlark file. Its `main()` returns a `Rig` naming the functions: `Rig().cue(f).probe(g).drill_probe(h, cases = [...])`.
- **Helpers and sample data** live in the rig folder. `load()` paths start at the rig folder; `..` and absolute paths aren't allowed.
- **`.oughta/shared/`** holds helpers several rigs use. It's hashed into every rig, so editing anything in it makes every rig `MODIFIED`. Keep it small and stable; prefer self-contained rigs.
- **Another rig** can be loaded by ought name: `load("rig:backups_fresh", "judge")`. Its folder becomes part of the loading rig's hash. Meta-oughts use this.
- **`state/`** holds the rig's readings (`last.json`, `last.output`, `history.jsonl`) and its store (`store.json`, one value kept between readings). It's git-ignored, local to each machine, never hashed, and safe to delete: the ought loses only its readings and its store. Its drift is unchanged, and it has no verdict until it's read again. A `last.json` or `store.json` that isn't JSON, or has a field missing, added or of the wrong type, counts as deleted; its layout and key order don't matter. A folder holding only `state/`, as git leaves one after a pull deletes or renames an ought, isn't a rig folder.

## Shared fixtures

A value several probes need, and that is slow to make, can be made once per run instead of once per probe: declare it in `.oughta/shared/` as a `SharedFixture`, with the function that creates it and its time limit, and have each probe ask for it.

```python
# .oughta/shared/site.star
def crawl_documentation_site(ctx: SharedFixtureContext) -> dict[str, int]:
    output = ctx.run_command(["python", "tools/crawl.py", "docs/site"])
    if not output.is_ok:
        fail(output.error.message)
    return json.decode(output.value.standard_output)

PAGE_STATUS_BY_PATH = SharedFixture(crawl_documentation_site, timeout_in_ms = 120000)

# in a rig
load("shared:site.star", "PAGE_STATUS_BY_PATH")

def probe(ctx: ProbeContext) -> Verdict:
    page_status_by_path = ctx.use_shared_fixture(PAGE_STATUS_BY_PATH)
    if not page_status_by_path.is_ok:
        return Verdict.Unknown(page_status_by_path.error.message)
    ...
```

The first probe of a run that asks starts the creation, and every probe that asks gets the same frozen JSON value, or the same error. The function gets a `SharedFixtureContext`: commands, files and the run's time, but no store, ought name or previous reading, so the value doesn't depend on which probe asked first. Cues and drills don't use fixtures. The details are in `oughta help contract`.

## Ownership

Rigs are written by agents and committed. Humans read them but don't edit them: to change what a rig does, change the ought and have an agent rebuild the rig. A hand edit shows up as `MODIFIED` and fails every run until re-locked.

`oughta` is the only thing that runs rigs: a native test tool that picked up `.oughta/` would ignore cues and record no readings. Most skip it already: Go's `./...` and pytest skip hidden folders, and Cargo only looks in its own folders (`src/`, `tests/`, `examples/`, `benches/`). If one doesn't, add an ignore rule for `.oughta/` to that tool's config.

More: `oughta help rig`, `oughta help contract`.
