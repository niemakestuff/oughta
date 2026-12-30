# Changelog

All notable changes to this project are documented here. This file is maintained by release-plz from Conventional Commits.

## [0.3.2](https://github.com/niemakestuff/oughta/compare/v0.3.1...v0.3.2) - 2026-12-30

### Added

- *(lock)* note an intent's doc the rig never reads

### Fixed

- *(rig)* time a cue or probe from the instant its limit starts

### Other

- *(agents)* leave scheduling and other machine changes to the human
- close the small tasks buried in session c5952bc5
- *(readme)* keep every paragraph short for readers who skim
- *(design)* add the occasional audit and a comparison to the docs note
- *(design)* add the principle fast, without rushing
- add the benchmarks and the design note on docs over a workflow
- *(pinning)* say the same about unpinned tools everywhere
- *(agents)* put each rule agents missed where they act on it

## [0.3.1](https://github.com/niemakestuff/oughta/compare/v0.3.0...v0.3.1) - 2026-12-23

### Fixed

- *(errors)* name e0104's file from the project root with forward slashes
- *(init)* replace .oughta/.gitignore rather than writing into it
- *(spec)* name the link-checked-out-as-a-file exception in the loading oughts

### Other

- run the gate's test programs alongside the oughts
- gate on the guarantees and unit tests only and share the build with the rigs
- *(mechanisms)* check state read under the guard and drift worked out once
- read oughts with the build under test and rerun every stranded attempt
- *(agents)* move the project rules from agent memory into agents.md
- name the oughta package when installing the pinned release
- *(init)* say an end marker before the section is kept, not e0802
- *(state)* say what deleting state loses and that history_length is bytes
- *(rigs)* list every global a rig sees
- *(cli)* check hidden flags and aliases against the declared commands
- *(help)* cover an ambiguous topic and state the reverse resemblance rule

## [0.3.0](https://github.com/niemakestuff/oughta/compare/v0.2.3...v0.3.0) - 2026-12-23

### Added

- *(run)* count test files a shared fixture runs for the probes using it
- *(run)* point out probes that run tests outside the boundary
- *(rigs)* parse csv with csv.decode
- *(drill)* let a drill case expect a text in the reason
- *(status)* say why a group's derived verdict is unknown
- *(run)* say a pass with drift doesn't count until locked
- *(init)* say who reviews what at setup
- *(rigs)* run commands in a working_directory with standard_input
- *(rigs)* parse yaml with yaml.decode
- *(rig)* add ctx.list_files and ctx.hash_files
- *(help)* add help search and the doc fixes from issue 6 feedback
- [**breaking**] drop run_command_as_verdict and json exit_code and drill fields
- [**breaking**] record that every name says what it is in its context
- *(audit)* [**breaking**] give audit logs a required format_version
- *(lock)* [**breaking**] name the lock's version field format_version
- *(audit)* [**breaking**] rename when_hash to checked_hash in audit logs
- *(spec)* [**breaking**] rename the spec field when to checked

### Fixed

- *(audit)* refuse a log that isn't utf-8 with e0601 at its line
- *(rig)* type Rig() so misuse of the builder is caught at load
- *(rig)* compare a verdict with Verdict.Pass instead of erroring
- *(rig)* name a bad store type in a context annotation
- *(main)* report a crash anywhere after parsing as a bug, exit 3
- *(output)* leave colors to CLICOLOR and TERM, never to CI
- *(run)* count only what a command runs as its program, not words it reads
- *(state)* count a last.json missing a nullable field as damaged
- *(rigs)* run git status and diff without optional locks
- *(drill)* give the drill command in e0201 and the whole-set form
- *(help)* leave code fences out of help search
- *(rig)* keep localappdata and appdata in the windows minimal environment
- *(rig)* name the part of a value json can't keep instead of printing it
- *(rig)* say how to write a tuple type and format without a width
- *(spec)* say how to fix a yaml value, a when key and a file holding itself
- *(help)* point an unknown help topic at help search
- *(run)* give the command to read missing oughts anyway once
- *(lock)* pair renames and relay no change after an upgrade
- *(run)* carry on when the system refuses a thread

### Other

- *(reference)* list every field of the json output
- *(upgrade)* add the 0.2.0 steps and match the sections to the changelog
- *(hash)* run the special-file hash test from its rig, renaming each pipe
- *(rigs)* cover stuck fixtures, stuck readings and interrupting them
- *(run)* refuse threads to run_command and the watchdog
- *(rigs)* check the parameter names oughta passes by name
- *(rigs)* check a reading's own 5-second load limit
- *(rigs)* check hash_files follows bytes and times out as TimedOut
- *(run)* show an interrupt while hashing the boundary again writes nothing
- *(one-warning)* name the outside-tests note and check every advisory line
- *(migrate)* read a moved test's assertions against the ought's intent
- *(rig)* say a shared function can build a whole rig
- *(migrate)* check a claim about a file against the file itself
- *(cookbook)* add a recipe for checking a long-running service
- *(rig)* say how to annotate *args and walk nested data
- say who reviews what in the readme, the agents page and the guide
- *(cookbook)* pin a rust toolchain by running cargo in the rig folder
- *(cookbook)* pass the judge its prompt on standard input
- fingerprint and list files with ctx.hash_files and ctx.list_files
- list renamed oughts among the lock summary's changes
- *(rigs)* name g15 after what it guarantees
- *(init)* say in its help what init does without a terminal
- *(rig)* fingerprint the example cue with two git calls
- *(cookbook)* add a recipe for checking a command-line program
- *(cookbook)* show the shared test-run fixture and other runners
- qualify drill coverage, python -B and spec line endings
- *(invoking)* gate event-based checks with a variable and explain ci drill
- *(pinning)* pin tools without a pin file by an expected version
- *(contract)* list type forms, parallel readings, temp folders and dates
- *(cookbook)* fingerprint untracked contents in example cues
- *(rig)* put starlark habits and the boundary first, and fill gaps
- *(rig)* fingerprint untracked contents in the example cue
- *(agents)* treat own decisions as proposals and name drift for red
- *(spec)* cover slow probes, file oughts, renames and removal
- [**breaking**] rename run.lock and state/.lock to run.guard and state/.guard
- Merge branch 'work/robust'
- keep each glossary term to its meaning, and check that it stays so
- call the field checked everywhere, and check that it stays so
- show oughts about goals outside software
- [**breaking**] drop the readers of files older oughta versions wrote
- add oughta help upgrade, a step-by-step upgrade guide

## [0.2.3](https://github.com/niemakestuff/oughta/compare/v0.2.2...v0.2.3) - 2026-12-21

### Added

- *(init)* install the lockfile's oughta in ci, warn when it differs
- *(init)* rerun ci jobs github leaves without a runner
- *(init)* cancel a ci run a newer push replaces

### Fixed

- *(ci)* rerun stranded jobs after 6 minutes and never fail the watcher
- *(rig)* retry a command whose file is busy, build sandbox binaries once
- *(init)* offer the missing rerun workflow, yes by default

### Other

- watch reruns of stranded jobs and run macos jobs on macos-15
- don't rerun a stranded job when another job failed
- *(spec)* ask for a reason only when the human wants one for every ought
- *(spec)* write only a reason someone gave, never a guessed one
- *(spec)* put why an ought exists in a comment above it

## [0.2.2](https://github.com/niemakestuff/oughta/compare/v0.2.1...v0.2.2) - 2026-12-21

### Added

- *(spec)* let a wip abstract ought have no children

## [0.2.1](https://github.com/niemakestuff/oughta/compare/v0.2.0...v0.2.1) - 2026-12-20

### Added

- *(init)* tell agents to run a dev dependency oughta through the project
- *(init)* shorten init's lines and set up github ci by default

### Fixed

- *(init)* name only the file on every created line
- *(init)* check out with actions/checkout v7, which handles sha-256 repositories
- *(output)* drop bidirectional controls from human output
- *(rig)* refuse to read a file larger than 16 mib
- *(output)* drop control characters from project text and errors
- *(init)* give the ci workflow's token read access only

### Other

- *(readme)* add oughta to the project as a dev dependency first
- read the oughts with oughta v0.2.0

## [0.2.0](https://github.com/niemakestuff/oughta/compare/v0.1.1...v0.2.0) - 2026-12-19

### Added

- *(rig)* create shared fixtures once per run for every probe that asks
- *(rig)* [**breaking**] check the api design rules and refuse calls on verdicts
- *(rig)* [**breaking**] give cues and probes their own context types
- *(run)* try a cue over its limit once more before giving e0420
- *(help)* name the one topic an unknown help topic resembles
- *(json)* give status entries and run rows the detail human output shows

### Fixed

- *(rig)* report a stuck shared fixture under the one e0421 error
- *(rig)* name each role's context in the hint for an untyped ctx
- *(lock)* write nothing when interrupted while hashing the boundary
- *(output)* read color settings through anstyle-query, not oughta's own code
- *(lock)* keep rig folders when oughts/ doesn't exist
- *(lock)* quote lock keys yaml would read as numbers
- *(lock)* keep orphan folders while a locked ought has no rig folder
- *(drift)* make an ought with only an ignored rig.star broken, not missing
- *(docs)* favor no ai vendor: no default judge in the model judge recipe
- *(cli)* end quietly with the usual exit code when output is closed early
- *(lock)* drop control characters from a rig's text in lock output
- *(help)* show --version in oughta help COMMAND, as --help does
- *(drift)* don't take a folder holding only state/ for a rig folder
- *(lock)* say intent or when changed on the rig unchanged line
- *(command)* say a missing command path isn't found, not on PATH
- *(command)* forget the process group of a timed-out command
- *(run)* exit 130 on an interrupt while waiting for the project lock
- *(init)* ask to update an out-of-date agents section
- *(init)* read .oughta/.gitignore lines as git does
- *(hashing)* count named pipes and devices by their path, never read them
- *(run)* raise the open-file limit so runs of many oughts fit on unix
- *(run)* report the same unwritable reading every time
- *(init)* keep AGENTS.md prose that mentions markers or isn't utf-8
- *(status)* count --depth within each target's own view
- *(status)* round ages down from the exact time

### Other

- *(glossary)* define shared fixture and allow its types in annotations
- *(rigs)* call sample data samples, leaving fixture to shared fixtures
- *(rigs)* follow the renamed rig api in the remaining tests
- call sample data in a rig folder sample data, not fixtures
- *(guarantees)* say what g08 kills and that json errors skip interrupts
- *(rigs)* cover drill fail with ok drift, probe default, tty colors
- *(history)* append a reading without reading history.jsonl
- *(drift)* check only the rig folders a command needs, the rest on all cores
- *(agents)* say that oughta help lists commands and topics, not codes
- *(errors)* say how help topics match instead of promising a code list
- *(contract)* say which processes a probe timeout kills
- *(rigs)* move the last backlog tests into their rigs
- *(rigs)* move the src, self-hosting, command and release tests into their rigs
- Merge branch 'work/migrate-pilot'
- teach keeping a verdict-deciding native test in its rig folder
- *(rigs)* run verdict-deciding native tests from rig folders
- Merge branch 'work/state-fix'
- *(lock)* warn that locking a renamed wip ought deletes its old folder
- *(guarantees)* list processes a system service starts as a gap
- *(guarantees)* list a setsid escape from a run_command timeout
- *(guide)* say a hard link to AGENTS.md keeps the old section
- *(guide)* say a plain init re-run offers to update the agents section
- Merge branch 'work/scale-2'
- *(run)* write readings on four threads per core
- *(hash)* walk and read the boundary on all cores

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
