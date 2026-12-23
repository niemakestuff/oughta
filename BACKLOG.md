# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- Move the project rules still in Claude's private memory for this repository into AGENTS.md, and delete them from memory.

## Backlog

- Pre-release audit (`.oughta/audits/20261222T230415Z-534o.yaml`) findings skipped by the fixers, for a decision: 88 (some duration or limit flags still only covered through finding 12), 168 (a cross-platform test that a command's parent is the oughta process: needs a helper binary), 92 (fsync and read-under-guard order can't be seen by a test: review-only), 209 (project-relative paths in E0104), and the MSRV-changelog part of 111 and 211 (a rig linking Cargo.toml's history to the changelog)
- Audit finding 185 (`output_reaches_any_terminal`), skipped before the release: output on a terminal is only checked with TERM unset; the fix needs an `--env` step in `.oughta/shared/sandbox` and an env parameter for `run()` in `shared/sandbox.star`, which makes every ought drift, so do it with other shared changes

## Later

- Feedback farm: count a planted bug only after showing it changes the subject's behavior (one of round A's didn't), hand bug planting to an isolated session so the orchestrator's context stays small, and run the audit step every round (it found what planted bugs couldn't).
- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

- Release v0.3.1 (release-plz PR #9, the audit's minor fixes)?
