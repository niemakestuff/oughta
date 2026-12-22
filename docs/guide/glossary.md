# Glossary

Every term has exactly one meaning in oughta and its docs.

| Term | Meaning |
|---|---|
| **ought** | Something that ought to be true. Every key-with-a-map in a spec file, every spec file, and every directory under `oughts/` is an ought. Each has an intent (empty for directories). |
| **concrete ought** | An ought with a `checked`. Has a rig, no children. |
| **abstract ought** | An ought without a `checked`. Has children (none yet while WIP), no rig; its verdict is derived from them. |
| **WIP** | An ought with `wip: true`, or under one. Never runs; counts as not passing only while it still has a lock entry. |
| **spec** | The tree of oughts in `oughts/`. Written by agents from the human's requests; humans may read or edit it. |
| **intent** | The prose of an ought: what ought to be true. |
| **checked** | The prose of a concrete ought: when to look. `always` = every run. |
| **cue** | The rig function that decides whether to look *now*. Returns `True` or `False`. |
| **probe** | The rig function that looks and reports. Returns a `Verdict`. |
| **rig** | Everything a concrete ought's cue and probe need: `.oughta/rigs/<name>/`. Agent-written. |
| **shared** | Helpers several rigs use: `.oughta/shared/`. Always hashed into every rig. |
| **shared fixture** | A value several probes use in one run, declared once in `.oughta/shared/` with `SharedFixture(...)`: the first probe that asks creates it, the others reuse it until the run ends. |
| **subject** | The thing an ought judges: product code, a machine, a sensor, the world. Never "code" or "implementation". |
| **native tests** | Tests run by a language's own tooling (`cargo test`, `pytest`, …). |
| **reading** | One run of a probe (or of a cue that errored). History is a list of readings. |
| **verdict** | Result of a reading: `PASS`, `FAIL`, `UNKNOWN`, `ERROR`. (`SKIPPED` = the cue said don't look; not a verdict.) |
| **drill** | A run of a rig's drill probe against its cases (`oughta drill`), giving `DRILL PASS`, `DRILL FAIL` or `ERROR` if it couldn't run; drill results are never stored. A rig without a drill probe gets a real, stored reading instead. |
| **drift** | How the lock compares to the spec and the rigs: `OK`, `WIP`, `MISSING`, `STALE`, `MODIFIED`, `BROKEN`, `ORPHAN`. |
| **meta-ought** | An ought whose subject is other oughts. |
| **lock** | `.oughta/oughta.lock`: hashes linking each ought to its rig. |
