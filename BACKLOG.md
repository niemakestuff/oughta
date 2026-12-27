# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- Decide, by experiment, how oughta should keep agents from missing the docs and skipping steps: build variants (docs only; docs plus audits; hints and gates in the tool's output; a workflow that drives the harness CLI step by step; agent-driven with a tool-triggered review at lock), run isolated agents on the same tasks with each, and compare planted bugs caught, documented ways followed, steps kept, time and tokens. Answer by 2026-12-31.
- Real benchmarks, run with the experiment above: agents working without oughta and with it, on new projects and on existing ones (adding features and fixing bugs), compared on what matters (requirements kept, regressions caught, rework, time and tokens); show the results in the README.

## Backlog

- #10 `oughta init` could be improved (the issue is a screenshot of init's output; see Questions).
- #11 The generated user CI defaults to every platform with no way to choose fewer.
- #12 Agents don't think of giving feedback on oughta unless asked.
- #13 Migration report. `help migrate`: which side wins while migrating (the code, until done), a plan for large migrations, moving whole suites into rigs as the default (with shared test-runner fixtures and the per-file setup cost), what to do with docs, plans and CI afterwards, running oughts by area while others are edited.
- #13 CI: read oughta's version from pnpm, yarn and bun lockfiles and mise/`.tool-versions`; harden the workflow (installer checksum, `persist-credentials: false`); `init` asks whether CI runs `drill` or `run`; agents and migrate say CI runs the checks through oughta and drop the old suite.
- #13 The AGENTS.md section isn't stable under Markdown formatters (Prettier, Oxfmt reflow it, init rewrites it).
- #13 Steering: `help agents` names shared fixtures, and says to `oughta help search` before claiming oughta lacks something; migrate points to shared fixtures; the shared-helpers rule in `cookbook/native_tests` stated language-neutrally and in `guide/hashing-boundary`; why an ought is WIP goes in a YAML comment; `drill --help` says a rig without a drill probe runs its real probe.
- #13 Hashing: a rig's hash covers only the `.oughta/shared/` files it loads, so adding or editing a shared file doesn't make unrelated rigs MODIFIED; a declared dependency on another rig's folder.
- #13 "boundary modified during the run" names the file, and ignores changes outside what the drilled ought hashes.
- #13 Trying a probe on the real subject without recording a reading (decide: drill's real-probe path, or a read-only command).
- #13 Rig language: regex and TOML (and maybe XML) decoders; `list.count` (or listing it among the Python habits); `run_command` merging stdout and stderr; host OS for platform-only tests (or a documented way under G21); shared fixtures taking environment variables.
- #13 Shared running processes for one run (a fixture that starts a server and hands probes its address): test whether it works today, then a recipe or a first-class way.
- #13 Rename `JUDGE` in `cookbook/model_judge` to what it holds, and say whether the naming rules cover environment-variable names.
- #13 JS/TS tests moved into rig folders lose their package's module resolution (and the same in other languages): a general pattern for tests that live in rig folders but run as part of their package.

## Later

- Feedback farm: count a planted bug only after showing it changes the subject's behavior (one of round A's didn't), hand bug planting to an isolated session so the orchestrator's context stays small, and run the audit step every round (it found what planted bugs couldn't).
- Improve the README.
- Checking as things happen, for cues tied to events that `oughta run` can't check after the fact (`before every commit`, `whenever a delivery arrives`, `when a guest checks in`): a daemon, cron jobs or something else. Design it first, and consider instead banning event-type cues.

## Questions

- #10 has only a screenshot of `oughta init`'s output: what should change in it?
