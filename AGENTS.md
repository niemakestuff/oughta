# Working on oughta

- Improve, without bloat: add what clearly makes `oughta` better, and nothing that doesn't earn its place. An addition earns it when it removes workarounds people keep writing, makes a common task simpler or a wrong answer impossible; prefer widening what exists (an argument, a value) over a parallel feature, and remove what an addition makes redundant (`oughta help design/principles`). The principles aren't absolute: when dropping or bending one would clearly improve `oughta`, do it, and say which and why.
- If something new seems needed but brings only a small gain, don't build it: open an issue (`oughta help feedback`) or add the proposal as a `wip` ought, with what it replaces or why nothing can. Open questions, flaws and possible simplifications go to an issue too, or for this repository's own work to `BACKLOG.md`.
- Work test-first. Every guarantee (G1, G2, …) has a native test named after its ID (`g01_…`) and a row in `docs/reference/guarantees.md`. IDs are never reused; G13 and G23 are retired. A new edge case where `oughta` could give a wrong or misleading answer is a proposed guarantee: an issue or a `wip` ought.
- A rig's check lives inside the hashing boundary (its rig folder, `.oughta/shared/`, loaded rigs): the code that decides a verdict is hashed, so editing it is drift. A native test that decides a verdict lives in its rig's folder: `test.rs`, wired into the `rigs` test target in `tests/rigs.rs`, or `unit.rs` for private items, declared in the module under test; the rig runs it with `run_rig_tests` (`.oughta/shared/cargo_test.star`). A rig runs tests from `tests/` or `src/` only for an ought about those tests. The `checks_inside_the_boundary` ought fails on a rig that does it to check a behavior.
- Native tests stay the ground truth for core logic (exit codes, drift detection, hashing, spec validation): if these broke, a self-run could report everything green. Oughts cover higher-level behavior and don't replace them. Native tests come in three kinds:
  - **Unit:** normalization and hashing (`rig_hash` changes on any edit, add, delete or rename in the rig or `shared/`; ignored files never affect it), every drift case, returned value to verdict (every way to get `ERROR`), spec validation errors.
  - **Integration:** `assert_cmd` against temporary projects built from samples, with real Starlark rigs that run small helper binaries.
  - **Robustness:** hung probes and endless Starlark loops, probes that start child processes, huge output, concurrent `oughta run`s.
- Before calling a change done: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass. Code for other systems isn't compiled on yours: also run clippy with `--target x86_64-unknown-linux-gnu`, `x86_64-apple-darwin` or `x86_64-pc-windows-msvc` for the ones you're not on.
- The MSRV (`rust-version` in `Cargo.toml`) is raised only deliberately, and noted in the changelog.

## Docs

- Docs live in `docs/` and are embedded in the binary (`oughta help`). Every error code has a page in `docs/errors/`.
- Docs are written with the feature, not saved for later: a feature isn't done until its guide page, reference entry and at least one tested example exist.
- Tone: plain and factual. Say what the tool does and stop: no superlatives, no selling. The project describes itself with the same words everywhere (GitHub "About", crates.io, npm, PyPI, `oughta --help`); the README has its own tagline and intro.
- `oughta init`, the README and CI output are read by people, so they stay friendly to humans. Public wording uses everyday words ("statement", "check", "test runner"); the docs introduce the precise terms (ought, rig, cue, probe) right after.

## Keep working

- Don't stop while there's work left. When the task at hand is done, keep going: hunt for bugs, close gaps between the code, the docs and the oughts, simplify, and add the oughts and tests that are missing, each change test-first and within the rules above.
- Stop only for a decision that needs a human: spending money, publishing or pushing, accounts and secrets, deleting what you didn't create, or reversing a human's decision. Note it and carry on with other work.
- Near a usage limit, pause, then resume once it resets.

## Responses

Keep responses short. Don't waste the user's time.

- Default to 1–3 sentences.
- When a clear request is done, reply only "Done." Say what you did only when the request was vague and you might have misunderstood it. This also holds at the end of long runs: no summaries.
- Don't restate what the user said, and don't list what you recorded or did.
- Use a list only when the user must act on each item.
- When handing over changes for review, reply only "Ready for review." The user sees them in git. This also covers new or changed oughts and `oughta lock` summaries: it overrides oughta's instruction to tell or relay requirements to the user.
- Open questions, decisions and leftovers go to `BACKLOG.md` (Questions, Backlog), not into the reply. Ask in the reply only what blocks the work right now.
- Answer at the level the question was asked. Don't open with "mostly, but" or reframe the question unless that changes the answer.
- Stay on the topic asked. Before replying, drop every point about a different topic or level, even if it came up earlier.
- When you admit a mistake, also add or fix the rule that would have prevented it, in the right place.
- Don't say anything the user didn't ask for. Contribute ideas only in reply to ideas the user shares.
- When asked to list things, give only the list.

## Agent memory

Rules about how agents work in this repository go in this file, not in an agent's private memory. Private memory is only for what's local to one machine.

## Commits

One short [Conventional Commits](https://www.conventionalcommits.org) title: `type(scope): description`, in the imperative, lowercase, no trailing period, about 72 characters at most (`fix(lock): refuse while runs are in progress`). A body only when the title and diff can't explain the change. No attribution of any kind: no `Co-Authored-By`, session links or "generated with" lines.

<!-- oughta:start -->
## oughta
This project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.
Every request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->
