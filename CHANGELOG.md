# Changelog

All notable changes to this project are documented here. This file is maintained by release-plz from Conventional Commits.

## [0.1.1](https://github.com/niemakestuff/oughta/compare/v0.1.0...v0.1.1) - 2026-12-19

### Added

- *(audit)* refuse a log that ends before it starts with e0609

### Fixed

- *(output)* write to msys terminals on windows without the console api
- *(run)* refuse --drift OK on run and drill as the help says
- *(spec)* give .inf and .nan the error of any other number
- *(spec)* refuse names longer than a folder name can be
- *(spec)* refuse merge-conflict markers in spec files
- *(rig)* check store nesting before printing a value of the wrong type
- *(rig)* stop suggesting the result attribute that was just refused
- *(rig)* rebuild stored records by the field their constructor refused
- *(audit)* refuse a finding whose earlier is itself
- *(npm)* exit 2 when the launcher can't start oughta
- *(output)* drop escape codes from reasons and output in human output
- *(rig)* take context members' first arguments only by position
- *(state)* retry a rename over a file another program holds on windows
- *(command)* pass minimal environment values that aren't unicode
- *(rig)* write a store of any number of records
- *(rig)* read a loaded rig's store as its own type in a created context
- *(run)* parenthesize a cue-skipped error's one-line reason
- *(output)* round probe times half up, as whole milliseconds
- *(output)* keep every character in json output, del included
- *(init)* treat an agents.md holding only a byte order mark as empty
- *(rig)* say to use % or .format() when a rig uses an f-string
- *(project)* keep a root that isn't valid unicode as it is
- *(rig)* never let a probe pass after its command hit the probe's limit
- *(lock)* read the spec and lock only under the project lock
- *(spec)* refuse null as an ought name, which the lock can't hold
- *(rig)* word run_command timeout errors as .probe does
- *(rig)* stop oughta when a rig runs past its deadline without a statement
- *(cli)* give crashes their own exit code
- *(spec)* refuse symlinks checked out as plain files
- *(command)* pass programdata to commands on windows

### Other

- *(self-hosting)* count a native test named after an ought as backed
- *(fsutil)* run the held-file rename test on every system
- Merge branch 'work/hunt-5'
- Merge branch 'work/dec-runtime'
- *(rigs)* read skipped tests as unknown, gate platform-only ones
- *(guarantees)* say a probe's time can include loading oughts it names
- Merge branch 'work/dec-output'
- *(rig)* show batch files get quoted, unexpanded arguments on windows
- *(errors)* write every coded message in error.rs and group the codes
- *(yaml)* read the spec, lock and audit logs through one reader
- Merge branch 'main' into work/scale-1
- *(run)* load only the rigs that run x and lock x use
- Merge branch 'work/gaps-1'
- match the reference, contract and e0205 pages to the binary
- Merge branch 'work/hunt-1'
- Merge branch 'work/audit-b'
- *(spec)* regroup rig oughts and pin run_command arguments
- *(rigs)* strengthen native tests behind rig and workflow oughts
- *(mechanisms)* show each mechanism at the point its intent names
- *(guarantees)* cover every case the guarantee intents name
- keep the cloud-files and ctrl-break skips until skips are decided
- *(drift)* cover the run, state and history cases audits found weak
- *(cli,init)* close audit gaps in cli and init checks and regroup oughts
- *(rig)* teach choosing the check, and add a model-judge recipe
- Merge branch 'work/panic-exit'
- *(rig)* keep everything that decides a verdict inside the boundary
- *(readme)* rewrite with animations, examples and a comparison
- describe oughta as a source of truth for ai agents
- assess drift, write readings and run lock gates on all cores

## [0.1.0] - 2026-12-18

The first release: a test runner where each test is a plain-English statement and a small program
that checks it.

- `oughta init`, `status`, `run`, `drill`, `lock` and `history`, and the docs built into `oughta help`.
- Statements (oughts) in YAML under `oughts/`, checks (rigs) in Starlark under `.oughta/rigs/`, run
  by oughta itself on Linux, macOS and Windows.
- Drift detection: a changed statement or check is reported until `oughta lock` accepts it.
- Audit logs in `.oughta/audits/`, validated by every command.
- Installs with cargo, npm and pip, all from the same binaries.
