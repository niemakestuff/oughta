# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

- [seen 1] documented, missed (the costliest kind): all 10 rigs of a backup-rotation script ran the project's own `test-rotate-backups.sh`, outside the hashing boundary; with a real bug in the script and one line of that test weakened, every ought stayed PASS with no drift. `help agents` and `help rig` both say not to, and the agent read both. Put it in its path: when a probe runs a command whose program or script is a test outside the rig's hashing boundary (a project file whose name or folder says test or spec, or a test runner: `pytest`, `npm test`, `cargo test`, `go test`, `node --test`, `bats`), `oughta run` and `oughta lock` say once per ought that a test outside the boundary can be weakened without drift, and to check the behavior in the rig or move the test into the rig folder; an ought about the suite itself can ignore it (feedback farm: backup rotation script, haiku, oughta main at f07927f)
- [seen 1] documented, missed: migrating a test suite, the agent wrote an intent ("`$` in a replacement value is literal") that the tests it copied into the rig contradict (they assert `$` patterns work), so the check passes while the requirement is broken; only the independent audit caught it. `oughta help migrate` says to ask about a claim that conflicts with the subject, but nothing puts the tests against the intent: when a test moves into a rig, say to read each assertion against the ought's intent and ask the human about any that says more, less or the opposite (feedback farm: slugify adoption, sonnet, audit by opus, oughta main at f07927f)
## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
