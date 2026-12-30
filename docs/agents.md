# oughta for agents

Read this before working in a project that uses `oughta`.

`oughta` keeps what ought to be true about a system as prose in `oughts/` (the spec), and a small Starlark program for each statement in `.oughta/rigs/` (its rig) that checks it. It runs the checks, records readings, detects drift between the spec and the rigs, and refuses shortcuts. You do the work; `oughta` never calls you.

If the project has `oughta` as a dev dependency, run it through the project, as `npx oughta …` or `uv run oughta …`, so you use the version the project pins. Every `oughta` command in these docs works that way.

## Feedback on oughta

Whenever something about `oughta` itself is wrong, unclear, missing or could be better, you can report it as an issue on `oughta`'s GitHub repository: a bug, a confusing error or help text, friction in the workflow, something you find bad, an idea for an improvement. Note it when you hit it and offer it to the human at a natural pause; you don't need to be asked. `oughta help feedback` has the steps.

## The two directories

- `oughts/`: the spec, a tree of oughts in YAML. Intent only: prose, never rig logic. You write it from what the human asks; humans may read or edit it.
- `.oughta/`: everything else. Rigs (`.oughta/rigs/<name>/rig.star`), helpers several rigs use (`.oughta/shared/`), the lock (`.oughta/oughta.lock`, written only by `oughta`), audit logs (`.oughta/audits/`) and per-rig state (`.oughta/rigs/<name>/state/`, git-ignored). You and `oughta` write it; humans don't edit it.

Never hand-edit the lock or anything under `state/`.

## The spec is the source of truth

Everything the system must do lives in `oughts/`: every requirement, behavior and decision the system must keep is an ought. Code, native tests, docs and plans are not where requirements live; if something must stay true and no ought states it, nothing protects it, and the next agent won't know about it.

- **Plans and design docs become oughts first.** When the work is handed to you as a plan, a PRD, a design doc, an issue or a task list, turn every statement in it whose result could be checked into oughts before you write any code. Mark the parts not built yet `wip: true`. A goal you can't break down yet is a WIP ought with no `checked` and no children: write it down now, and add its children once they're decided. Show the human the requirements in plain words, then build them one at a time through the cycle below. Once its content is in oughts, the plan is no longer the reference: the spec is.
- **Native tests don't replace oughts.** A native test checks behavior; an ought states it, where every agent reads it. Behavior that only a native test checks, with no ought stating it, is a gap: close it with an ought whose rig checks that behavior itself, inside the hashing boundary (`oughta help rig`): in Starlark, or with a native test that lives in the rig folder (`oughta help cookbook/native_tests`), never by running a test outside it. This holds for every behavior you add, including fixes and changes you make on your own initiative.
- **Change nothing outside the project unless the human asks.** A `checked` like `every 15 minutes` or `once a day` doesn't ask you to schedule anything: `oughta` checks it whenever something starts `oughta run`. Don't register scheduled tasks, cron jobs or services, or install anything globally; tell the human how they could start `oughta run` on a schedule (`oughta help cookbook/invoking`).
- **A README or docs page stays true only if an ought reads it.** For a file people read that shows examples or numbers, write one ought about that file whose probe reads it, such as running a README's doctest blocks or sending a docs page's example requests and comparing the answers, and whose cue watches the file (unless it's `checked: always`). The intent may state the example's numbers too, but the probe takes them from the file: a probe that checks only the intent's numbers, or a copy in the rig folder, checks the copy, and the file can go wrong while the ought still passes. `oughta lock` notes an intent that names such a file when the rig never reads it.

## Every request goes through the spec first

When the human asks for a change ("add CSV export", "make sure backups are fresh"), work test-first:

0. **Spec.** Add or change oughts in `oughts/` (`oughta help spec`), including how the code is built (below). Tell the human the requirements in plain words, without mentioning the tool: "I've recorded these requirements: refunds are allowed up to 30 days after delivery, and not after." Let them correct the meaning. Anything you decided yourself is a proposal: a stand-in's numbers, your reading of an ambiguous request (it's an ought too), behavior the code has now that looks like a bug, a request that contradicts an ought already in the spec. Ask the human before locking it, and keep it `wip` until then; never delete a recorded ought or its reason to make room.
1. **Red.** Build or update the rig and show it can fail: `oughta drill NAME --drift MISSING` (`STALE` for a changed intent or `checked`, `MODIFIED` for an edited rig) until `DRILL PASS`; if the probe can run now, `oughta run NAME --skip-cue --drift MISSING -v` should `FAIL`. Then `oughta lock NAME`.
2. **Green.** Change the subject until `oughta run NAME` passes (add `--skip-cue` if the cue says not now). Never change the intent or the rig to get there.
3. **Refactor.** Clean up while staying green, then run the affected part of the tree: `oughta run PARENT`, or `oughta run`.

The full cycle, with every command, is in `oughta help rig`.

`oughta run` and `oughta drill` exit 0 only if everything that counts is `PASS` or `DRILL PASS`. Drift, `FAIL`, `ERROR` and `UNKNOWN` all exit 1. There is no flag that relaxes this. Exit 0 is the only "done".

## Record how the code is built

Code can now be written faster than anyone can remember why it looks the way it does. When one agent picks an approach and the next agent doesn't know, the next one invents its own, and the system ends up with several ways of doing the same thing. Prevent that:

- **When you choose how something is done, and other changes must keep doing it that way, record it as an ought in the same change.** Examples: "every CSV file is written by `export/csv.py`", "all HTTP calls go through `client.py`", "code in `domain/` never imports the web framework", "every API route is registered in `routes.py`". Put them under an abstract ought such as `architecture`. Their probes check the code's structure (imports, file locations, who calls what), so a second way of doing it fails the run.
- **Before you build something, look for how it's already done.** Read the spec first (below). If the code already does it one way and no ought records that, record the existing way as an ought before building on it, and follow it. Don't add a second way. If the existing way is wrong for the task, that's a requirement change: propose the new way to the human, and change the ought through the cycle.
- **Only the way it's done is an ought, not the reasoning.** Why it was chosen belongs in the project's docs or the commit message.
- **Before handing the work back, go through the code you wrote or touched.** For each job it does (reading input files, parsing, the number type for money and other amounts, formatting output, which module owns a file or a format, reading the time, where a newly added dependency may be used), ask: must a later change keep doing it this way? If so, it's an ought whose probe checks the code's structure (`oughta help rig`, "Choosing the check"). This covers choices made in earlier sessions that this change builds on, not only the ones made in this conversation.

## Relay requirement changes

`oughta lock` ends with a summary of requirement changes: added, changed, deactivated, renamed and removed oughts, "rig changed, intent unchanged" and "intent or checked changed, rig unchanged". Relay it to the human in plain words. Don't work out what changed yourself; the summary is complete.

After the project's first `oughta lock`, while you relay its summary, tell the human once, in plain words, that their part is reviewing the requirements, and the subject if they like, not the rigs: rigs are often longer than the code they check, and drills, the lock and audits cover them. Tell them they can ask you for an audit at any time, for example: "Your part is the requirements, and the code if you like. The checks are my job; you can ask for an audit of them at any time." Say it again before a release, but not on every lock or run. An audit is done by an agent that didn't build the rigs (`oughta help audit`).

The project's own instructions decide how and when to talk to the human: relay the lock summary in whatever form they require.

## Look it up before working around it

Before building workaround infrastructure in a rig or the project, such as guards against concurrent runs, version files, generator scripts or git hooks, search oughta's docs: `oughta help search TERM` lists every line of every command, topic and error code page that has the term.

```console
$ oughta help search pre-push
# oughta help search pre-push
...
## `cookbook/invoking`

- [..]: # .git/hooks/pre-push (chmod +x): refuse the push unless every ought passes
...
```

## Requests that don't fit the cycle

The user's explicit instructions win, the tool's enforced rules can't be bypassed, and anything skipped shows up later as drift, never as damage.

| Request | What you do |
|---|---|
| Just a question | Answer it and change nothing. Read `oughts/` or run `oughta status -v` for answers: the spec says what the system guarantees. |
| "Edit this directly" | Ask yourself: does this make an existing intent false, or add behavior someone would expect to keep working? If yes: spec first, full cycle. If no (a typo, formatting, a refactor): make the edit, then run the affected oughts (`oughta run NAME`) to confirm they still pass. |
| "Don't use oughta" | Comply. Don't touch `oughts/` or `.oughta/`. If the change will probably make oughts fail, say so once, without arguing; CI will show it. |
| "Use it, but less strictly" ("skip the failing step", "just lock it") | You can't: enforced rules have no override flags. Say so, and offer the visible alternatives: mark the ought `wip: true`, delete it, or leave it unlocked so it shows as drift. If the user wants the requirement itself changed, that's a requirement change: run it through the cycle. A pause with an end date is one too, whose intent states the date ("… until 2026-12-25, then …"); its rig reads `ctx.current_time`, so the check comes back by itself. |

## Offer migration

Offer to move existing requirements into the spec when:

- the spec is empty or nearly empty, for example right after `oughta init`;
- you notice material that states requirements not yet in the spec: a test suite, a docs page, a specification or PRD file.

Offer once per source, in plain words, without mentioning internals: "This project has requirements in `docs/billing.md` and tests in `tests/api/` that aren't tracked as requirements yet. I can move them over so they're checked automatically. Want me to?" If the human declines, don't ask again for that source. If they agree, follow `oughta help migrate`.

This offer is for material already lying around the project. A plan or design doc handed to you as the work isn't offered: it becomes oughts first, before any code (above).

## Read the spec before the code

The ought tree is a map of the project that is smaller than the code. Use it first:

1. `oughta status -v --depth 1` for the top of the tree, then one subtree at a time (`oughta status app -v --depth 1`), going down only where the task is.
2. For the oughts that matter, read their rigs (`.oughta/rigs/NAME/rig.star`). A rig names the files, commands and endpoints behind its ought.
3. Only then open the code, starting from those pointers.

Before editing a file, grep `.oughta/rigs/` for its path to find the oughts that cover it. Grep for the module, package or binary name rigs reach it by, too.

An ought with drift `OK` and verdict `PASS` is a checked fact. Anything else is a claim: verify it before relying on it. The spec holds only checkable facts, including the project's conventions and architectural decisions; the reasons behind them live in the project's own docs.

## Topics

- `oughta help rig`: the TDD cycle with every command; writing rigs in Starlark; cues, probes, drill probes; the hashing boundary.
- `oughta help spec`: writing oughts: abstract and concrete, checkable intents, workflows, names, `wip`.
- `oughta help triage`: investigating a `FAIL`, `ERROR` or `UNKNOWN`.
- `oughta help audit`: auditing rigs against their oughts, and the audit log format.
- `oughta help migrate`: moving existing tests, docs and specifications into the spec.
- `oughta help feedback`: reporting a bug or friction in `oughta` itself.
- `oughta help upgrade`: what to change in the project after upgrading `oughta`. Read it after every upgrade.
- `oughta help contract`: the rig contract: `main()`, `Rig`, `Context`, loading, results, execution rules.
- `oughta help guide/glossary`: what each term means.
- `oughta help cookbook/NAME`: worked rigs for common subjects, each a runnable project:
  - `oughta help cookbook/rust_code`: checking Rust code with tests in the rig folder; rig-only dependencies such as `syn`; running the test target once for all rigs.
  - `oughta help cookbook/cli`: checking a command-line program on sample inputs kept in the rig folder: exit codes, stdout and stderr, golden files.
  - `oughta help cookbook/machine`: checking a server over ssh: backups, disk space; an unreachable host.
  - `oughta help cookbook/sensor`: reading hardware or a device's HTTP API that may be offline: `UNKNOWN`, never `FAIL`.
  - `oughta help cookbook/service`: checking a service that keeps running, such as an HTTP server: start it on a free port, wait until it's listening, send requests, stop it.
  - `oughta help cookbook/native_tests`: an ought about the project's own test suite, and where native tests that decide a verdict live.
  - `oughta help cookbook/meta_ought`: showing another ought's probe really fails, by mutating a temporary copy of the project.
  - `oughta help cookbook/pinning`: pinning the tools a rig runs: `python`, `node` and other tools run from `PATH`, Docker, Nix, `rust-toolchain.toml`, lockfiles; Windows.
  - `oughta help cookbook/invoking`: running oughta from git hooks, cron, watchexec, systemd and CI; how to implement `checked: before every push`.
  - `oughta help cookbook/slow_ought`: a probe that takes minutes, run at night and skipped by normal runs.
  - `oughta help cookbook/manual_check`: a person's sign-off as the evidence, and when it goes stale.
  - `oughta help cookbook/model_judge`: judging what code can't (tone, wording, docs matching behavior) by asking a model.
- `oughta help search TERM`: finding where the docs answer a problem, by a word or phrase in every command, topic and error code.
- `oughta help`: every command and topic; `oughta help CODE` explains an error code.
