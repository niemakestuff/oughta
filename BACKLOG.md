# Backlog

The project's own todos, backlog and open questions. Everything here is done when Sessions, Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Sessions

What each session must still address, under the session's id and topic. A section goes when it's empty.

### c5952bc5: docs or a workflow (from 2026-12-25)

- The user reviews the README rewrite (`122a211`), pushed before their review.

## Now

## Backlog

- Keep each concrete ought to one claim, grouped under abstract oughts, instead of one ought holding several claims (a lumped ought fails, goes STALE and is reviewed as one; the audit can't find claims its children miss). For users: the docs (`help agents`, `help spec`) say so, the audit reports an ought that holds several claims, with oughts for both (about 2-3 hours). For this repository: split the ~300 of 738 concrete oughts that hold several claims (intents over ~40 words) into abstract oughts with focused children, one topic folder at a time, starting with `guides_agents_through_docs_not_a_workflow` (about 3-5 days).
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
- Find, with evidence, what stops agents skipping steps or rushing: the second problem of session c5952bc5's question, still unanswered. No version tested fixed it (steps the agent kept itself: plain docs 83%, rules where agents act 87%, plus an occasional audit 81%). It's likely not attention: putting rules where agents act barely moved it; untested guess: the agent judges a step not worth it or hurries to finish. The December runs and transcripts are deleted, so it needs a new round (`.agents/skills/benchmark`). The same round measures where the extra time with oughta goes (20 min against 8 without), as principle 9 asks.
- Turn the documented ways F still missed (25% of the often-missed ones, session c5952bc5's benchmark) into docs fixes where the agent acts: a project with no AGENTS.md for the sign-off line (`cookbook/manual_check` assumes one), a request left out of the spec, probe code pasted into several rigs instead of shared, work left in a draft ought.
- oughta's own test runs leave `.tmpXXXXXX` folders in the temp directory (10 from 2026-12-23, 6 from 2026-12-30, most empty, one a project with `oughts/` and `.oughta/`): find which tests leak them (a killed probe, a kept `TempDir`) and fix the cause.
- Benchmark harness: block commands that register schedules (`schtasks`, `Register-ScheduledTask`, `crontab`) in builder sessions, and after each trial compare the machine before and after (scheduled tasks, running processes, new files in temp and the home folder), failing the trial and listing anything left outside its folder. In session c5952bc5, trial agents registered real scheduled tasks, and a server and a file in the home folder outlived the cleanup.
- Benchmark harness: start each project's processes in a group that dies with the trial or scoring run (a Windows job object, a process group elsewhere), so nothing outlives a killed run, and drop `sweep.py`.
- A probe stopped at its limit says the fix in its reason, as a slow cue's does: `timeout after N ms: make the probe faster or raise its timeout_in_ms; a reading that times out isn't done` (about a dozen tests assert the bare `timeout`). In session c5952bc5, a trial agent left an ought that always timed out.

## Later

- Feedback farm: count a planted bug only after showing it changes the subject's behavior (one of round A's didn't), hand bug planting to an isolated session so the orchestrator's context stays small, and run the audit step every round (it found what planted bugs couldn't).
- Improve the README.
- Checking as things happen, for cues tied to events that `oughta run` can't check after the fact (`before every commit`, `whenever a delivery arrives`, `when a guest checks in`): a daemon, cron jobs or something else. Design it first, and consider instead banning event-type cues.

## Questions

- #10 has only a screenshot of `oughta init`'s output: what should change in it?
