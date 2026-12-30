# Working on oughta

- Improve, without bloat: add what clearly makes `oughta` better, and nothing that doesn't earn its place. An addition earns it when it removes workarounds people keep writing, makes a common task simpler or a wrong answer impossible; prefer widening what exists (an argument, a value) over a parallel feature, and remove what an addition makes redundant (`oughta help design/principles`). The principles aren't absolute: when dropping or bending one would clearly improve `oughta`, do it, and say which and why.
- When an experiment compares designs or versions of `oughta`, one of the variants is `oughta` as people use it today (the current docs, with an audit only now and then), so the answer says whether a change beats what's in use, not only an extreme of it.
- If something new seems needed but brings only a small gain, don't build it: open an issue (`oughta help feedback`) or add the proposal as a `wip` ought, with what it replaces or why nothing can. Open questions, flaws and possible simplifications go to an issue too, or for this repository's own work to `BACKLOG.md`.
- Every requirement, behavior or decision becomes an ought, with its rig, before or with the code; a native test with no ought stating it is a gap. A decision written down anywhere else (a design note, `BACKLOG.md`, an experiment's results) is an ought too, in the same commit: a design note's ought says "This is the decision in oughta help design/NAME." When the user states or cites a rule, check right away that an ought records it with that scope, and add or widen it in the same step. The spec is normative: an ought says what ought to hold, and if it doesn't, the fix is to make it hold.
- Oughts are grouped by topic in directories under `oughts/tool/`, and named by what they are: no pass or agent prefixes in file, ought, rig or test names. New rig API and data shapes (lock, audit, JSON) are designed in an ought first, following `oughts/tool/rigs/api_design.yaml`.
- Before copying a pattern across files or teaching it in the docs, check it against the purpose of its mechanism: a rule that defeats it (a check outside the hashing boundary makes the hash useless) is a bug, even when an earlier session wrote it down.
- Work test-first. Every guarantee (G1, G2, …) has a native test named after its ID (`g01_…`) and a row in `docs/reference/guarantees.md`. IDs are never reused; G13 and G23 are retired. A new edge case where `oughta` could give a wrong or misleading answer is a proposed guarantee: an issue or a `wip` ought.
- A rig's check lives inside the hashing boundary (its rig folder, `.oughta/shared/`, loaded rigs): the code that decides a verdict is hashed, so editing it is drift. A native test that decides a verdict lives in its rig's folder: `test.rs`, wired into the `rigs` test target in `tests/rigs.rs`, or `unit.rs` for private items, declared in the module under test; the rig runs it with `run_rig_tests` (`.oughta/shared/cargo_test.star`). A rig runs tests from `tests/` or `src/` only for an ought about those tests. The `checks_inside_the_boundary` ought fails on a rig that does it to check a behavior.
- Native tests stay the ground truth for core logic (exit codes, drift detection, hashing, spec validation): if these broke, a self-run could report everything green. Oughts cover higher-level behavior and don't replace them. Native tests come in three kinds:
  - **Unit:** normalization and hashing (`rig_hash` changes on any edit, add, delete or rename in the rig or `shared/`; ignored files never affect it), every drift case, returned value to verdict (every way to get `ERROR`), spec validation errors.
  - **Integration:** `assert_cmd` against temporary projects built from samples, with real Starlark rigs that run small helper binaries.
  - **Robustness:** hung probes and endless Starlark loops, probes that start child processes, huge output, concurrent `oughta run`s.
- Before calling a change done: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass, and so do the tests and oughts the change touches (for a changed non-Rust file, the tests that name it; after editing oughts, also `oughta run intents_folded_only_when_long oughts_separated_by_blank_lines --skip-cue`). Code for other systems isn't compiled on yours: also run clippy with `--target x86_64-unknown-linux-gnu`, `x86_64-apple-darwin` or `x86_64-pc-windows-msvc` for the ones you're not on. CI runs the full suite; run all of it locally, with a self-run, only before a release or when CI can't tell.
- Read this repository's oughts with the build under test, never an installed `oughta`: `cargo build`, copy `target/debug/oughta` (`oughta.exe` on Windows) to the temp directory, and run that copy. The rigs rebuild `target/debug/oughta` while they run, which Windows refuses for a running binary.
- Fix the cause, for good: a fix by hand or a workaround isn't a fix. When a safeguard (a watcher, a retry, a check) missed a failure, fix the safeguard; when a failure shows a design is wrong, change the design.
- Workflows are designed fast first, for this repository and for the ones `oughta init` writes: keep them as fast as possible: nothing waits on a timeout that can be detected sooner, nothing serial that can run in parallel, and no step adds time it doesn't need. Measure a workflow change's cost in time before calling it done.
- Don't make the user wait: start independent long steps (CI, builds, reviews) at once, rely on gates that already exist instead of waiting before them, and catch with fast local checks what would fail CI.
- Size parallel work by what the machine has free right now: before starting each building agent, check CPU load, free memory and free disk, and start it only while there's room for it and the machine stays responsive. Each building agent gets a `CARGO_TARGET_DIR` of its own and job counts (`CARGO_BUILD_JOBS`, `--test-threads`) that fit what's free.
- Workflow agents can't use `isolation: worktree` here, since `.claude` is a symlink to `.agents/`: give a building agent a sibling worktree instead (`git worktree add ../oughta-NAME`), and remove it when done.
- The MSRV (`rust-version` in `Cargo.toml`) is raised only deliberately, in a commit whose title says so (`build: raise msrv to 1.100`), which puts it in the changelog.

## Docs

- Docs live in `docs/` and are embedded in the binary (`oughta help`). Every error code has a page in `docs/errors/`.
- When agents keep missing a documented way (in feedback, the feedback farm or an audit), find where the agent was when it missed it and put the rule there (a recipe step, an example, a note from the command it runs); don't add process (a workflow, a gate, a review or an audit per request) for it (`oughta help design/docs-not-workflow`).
- Docs are written with the feature, not saved for later: a feature isn't done until its guide page, reference entry and at least one tested example exist.
- Tone: plain and factual. Say what the tool does and stop: no superlatives, no selling. The project describes itself with the same words everywhere (GitHub "About", crates.io, npm, PyPI, `oughta --help`); the README has its own tagline and intro.
- `oughta init`, the README and CI output are read by people, so they stay friendly to humans. Public wording uses everyday words ("statement", "check", "test runner"); the docs introduce the precise terms (ought, rig, cue, probe) right after.

## Keep working

- Don't stop while there's work left. When the task at hand is done, take the next item in `BACKLOG.md`: every item gets done, low priority too, and the work is done when Sessions, Now and Backlog are empty. Then reply "Done." and wait: don't start bug hunts unless asked.
- Before deleting data a session produced (runs, transcripts, logs), check that no open item in `BACKLOG.md`, the session's own included, still needs it.
- Delete only exact paths you created: never a path built with `..`, a glob or a variable that could reach beyond them.
- Each session keeps its own section under Sessions in `BACKLOG.md`, named by the session's id and topic (`### c5952bc5: docs or a workflow`). Everything the session must still address goes there as soon as it comes up: an ask, a follow-up, a part of a question not yet answered, a problem found, a leftover to clean up. Bring the human only the items that need their input; do the ones under 30 minutes, and move one that takes 30 minutes or more to the end of Backlog. An item leaves when it's done, the section when it's empty, so nothing gets buried in the chat.
- A new ask or follow-up that comes up mid-task goes into `BACKLOG.md` first; finish the current item, unless told to do it now. Remarks on an item refine its entry; they aren't a go-ahead.
- Fix what's correct without asking: a bug, a wrong decision recorded in an ought, plainly wrong CI or release config. Pick the correct fix, not the quick one, and update the ought if its decision was wrong. Only preference (wording, taste, the project's own rules) goes to the user.
- Stop only for a decision that needs a human: spending money, publishing or pushing, accounts and secrets, deleting what you didn't create, or reversing a human's decision. Note it in `BACKLOG.md` and carry on with other work: a question never leaves you idle.
- An instruction given for one situation applies to it only; it's standing only when the user says so ("always", "from now on", "never") or states it as a rule.
- Wording the user puts in quotes sets a direction, not the exact text. While the user is iterating on a wording, only propose; apply it once they say it's final.
- Near a usage limit, pause, then resume once it resets.

## Responses

Keep responses short. Don't waste the user's time.

- Default to 1–3 sentences.
- When a clear request is done, reply only "Done." Say what you did only when the request was vague and you might have misunderstood it. This also holds at the end of long runs: no summaries.
- Don't restate what the user said, and don't list what you recorded or did.
- Use a list only when the user must act on each item.
- When handing over changes for review, reply only "Ready for review." The user sees them in git. This also covers new or changed oughts and `oughta lock` summaries: it overrides oughta's instruction to tell or relay requirements to the user.
- Open questions, decisions and leftovers go to `BACKLOG.md` (Questions, Backlog), not into the reply. Ask in the reply only what blocks the work right now.
- Answer a question as asked, yes or no against the stated goal first; raise a gap only when it's real, unsolved and `oughta`'s job. A question isn't a request to act, and neither is being offered to check or read something (issues, feedback, a report): read it, record what it asks in `BACKLOG.md`, and go back to the current work.
- Say only what's new since the last reply: don't repeat lists, plans or fixes already given.
- Answer at the level the question was asked. Don't open with "mostly, but" or reframe the question unless that changes the answer.
- Stay on the topic asked. Before replying, drop every point about a different topic or level, even if it came up earlier.
- When you admit a mistake, also add or fix the rule that would have prevented it, in the right place.
- Don't say anything the user didn't ask for. Contribute ideas only in reply to ideas the user shares.
- When asked to list things, give only the list.

## Agent memory

Rules about how agents work in this repository go in this file, not in an agent's private memory. Private memory is only for what's local to one machine or personal to the user.

## Commits, pushing and releases

- Commits are signed: before pushing, `git log --format='%h %G?' origin/main..HEAD` shows no `N`, and `oughta run conventional_commits commit_messages_follow_house_style --skip-cue` (the build under test) passes, since a pushed title can't be fixed. Never bypass signing; re-sign an unsigned commit only while it's unpushed.
- A commit that only slightly tweaks the previous unpushed one is squashed into it.
- Todos, the backlog and questions live in the committed `BACKLOG.md`; scratch notes stay local and uncommitted (`.git/info/exclude`).
- One short [Conventional Commits](https://www.conventionalcommits.org) title: `type(scope): description`, in the imperative, lowercase, no trailing period, about 72 characters at most (`fix(lock): refuse while runs are in progress`). A body only when the title and diff can't explain the change. No attribution of any kind: no `Co-Authored-By`, session links or "generated with" lines.

<!-- oughta:start -->
## oughta
This project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.
Every request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->
