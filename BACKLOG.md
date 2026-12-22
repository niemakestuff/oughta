# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

Agent feedback from issue #6 (oughta 0.2.3, a test-first Rust session on Windows), to discuss how to handle. The items the agent itself found already covered by the docs are left out.

- Nothing prompts recording decisions as oughts: no lock reminders (decided); `help agents` gets a checklist line before handing over: list this conversation's decisions, including where a newly added dependency may be used, and check each has an ought.
- Project instructions should win on how to talk to the human: one line in `oughta help agents` that the project's own instructions decide how and when to communicate, relaying the lock summary in whatever form they require.
- A compile error is a weak red step: `oughta help rig` and the Rust cookbook could suggest a stub API first (compiles, does the wrong thing), so the red run fails on assertions.
- Rig-only dependencies leak into the subject's manifest (e.g. `syn` for syntax-tree checks): show a separate checker crate under `.oughta/shared/` with its own `Cargo.toml` and lockfile.
- Drilling Rust rigs doesn't exercise the Rust checker (the drill feeds canned `cargo test` output to the Starlark judge): say so in the cookbook and recommend checker self-tests in `test.rs` that feed it known-bad source.
- No map from a code file to the oughts that cover it: no command; `help agents` says to grep `.oughta/rigs/` for the file's path before editing it.
- Agents don't go back to the docs when they hit a problem; they build workarounds from memory. Suggested: a rule in `help agents` ("before building workaround infrastructure in a rig or the project, such as file locks, version files, generator scripts or git hooks, search oughta's docs"), and `oughta help search TERM` across all topics (decided: build it).
- `help agents` lists topics by bare name: give each a line saying which problems it answers (e.g. `cookbook/invoking`: run oughta from git hooks, cron, CI; how to implement `checked: before every push`).
- Advice sits one hop from where it's needed: link `cookbook/invoking` from the cue section of `help rig` and from `help spec`'s event-based example; put the shared-fixture tip in `cookbook/rust_code`; add pins without containers (`rust-toolchain.toml`, lockfiles) and Windows to `cookbook/pinning`.
- `help feedback` should start with a step 0: check each point against `oughta help` (commands, `--help`, every topic and cookbook), report only what's missing or wrong, and for docs gaps say where you looked first; documented-but-hard-to-find is still worth reporting.

## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
