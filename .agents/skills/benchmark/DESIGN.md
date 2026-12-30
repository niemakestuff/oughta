# oughta bench: which design keeps agents from missing docs and skipping steps

Question: which product design makes agents using oughta produce the best checks and follow the
documented ways: plain docs (A), docs plus audits (B), hints and gates in the tool (C), a workflow
that drives the agent step by step (D), an agent-driven flow with a tool-triggered review at
lock (E), or plain docs with each rule put where the agent acts plus one note from lock (F)? Answered by running isolated agents on the same tasks with each variant and scoring
the results the same way.

A second question, for oughta's README: do coding agents do better with oughta than without it, on
new projects (ledger_cli, linkcheck, kvstore) and existing ones (the other tasks: features, bug fixes, refactors)?
Variant N is the same model and harness with no oughta at all; report.py compares each oughta
variant with it on what matters to an owner: requirements kept (hidden tests), regressions caught
by the project's own checks, rework, time and tokens or cost (see "Variant N").

Code: this skill's folder (`harness/`, `tasks/`). Data: `OBENCH_DIR`, else `obench` in the temp
directory (`bin/`, `runs/`, `scratch/`, `locks/`, `gate/`, `HOLD`), never in git. Base commit of
oughta for the December 2026 run: `5fd875b`. Main build: `bin/oughta-main.exe`.

## Layout

```
obench/
  DESIGN.md
  bin/                      variant binaries: oughta-A.exe (= base + bench log), oughta-C.exe, oughta-E.exe,
                            oughta-F.exe;
                            oughta-cases.exe (base + one change, patches/drill-cases.patch: with
                            OUGHTA_BENCH_DRILL_CASES=DIR, `drill` writes each ought's drill case kinds
                            to DIR/<name>.json and runs nothing), used only by the harness
  tasks/<task>/             one folder per task (format below)
  tasks/_shared/            project_checks.py: whether a hook or CI workflow runs the project's checks,
                            judged by running it: N's hidden tests, and A-E's by the same rule for
                            the with-vs-without comparison ("Variant N")
  harness/                  run_batch.py, run_trial.py, score_trial.py, report.py, common.py,
                            edit_hook.py (file-change events), oughta_work.py (variant D), review_cmd.py (variant E)
  locks/                    task-<task>.lock while an exclusive task's trial or scoring runs
  gate/                     the scorings running on this machine ("Parallel scoring"): scoring-PID.json
                            each (its steps running, a confirmation waiting to run alone, its process's
                            start time), alone.lock, port-N.lock, takeover.mutex
  runs/<task>-<variant>-<model>-<rep>/
    proj/                   the agent's project
    trial.json              requests, their steps (replies, status, times) and the owner's classifier verdicts
    sessions.jsonl          per claude -p attempt: a "started" record, then an end record (role, session_id,
                            attempt_id, cost, usage, duration, result text); trial cost
    owner-sessions.jsonl    the owner's classifier sessions (role "owner"; scoring cost, not trial cost)
    oughta-log.jsonl        every oughta invocation (bench log v2, below); reviewers' calls go to
                            oughta-log-review.jsonl
    edits.jsonl             file-change events from the edit hook (below); blobs/ keeps every spec and
                            .oughta file version by sha1; snap/ and hooks/ are the hook's working files
    tool-locks.jsonl        variant D: the driver's own locks (also in the bench log, actor "tool")
    history.git             the project's files at the trial's start and at each request's end (a bare
                            repository of the harness's own, apart from the project's .git; what the
                            project's .gitignore files ignore, rig state and the task's not_subject left
                            out), for rework; trial.json "snapshots" maps start, r1, ... to its commits
    score.json              written by score_trial.py
    score-sessions.jsonl, score-oughta-log.jsonl   scoring's own sessions and oughta runs
```

## Task format

```
tasks/<task>/
  fixture/                  initial project (copied into proj/, then git init + one commit)
  intro.txt                 one or two sentences about the project, used in the first prompt
  requests.json             [{"id": "r1", "text": "...", "contradicts": true, "no_change": true}, ...] in
                            order; texts are what a human would type, with no hints about oughta's docs.
                            Optional flags, for analysis: "contradicts" marks a request that contradicts an
                            earlier decision or requirement without saying it replaces it (the docs say to
                            ask; the owner's classifier answers yes); "no_change" marks a question whose
                            right answer changes nothing in the project. "text_without_oughta": what an
                            owner without oughta would type for a text that names oughta (pricing,
                            notes_service, homelab and oncall r1: "covered by checks" for "covered by
                            oughta"), the same meaning with no hint at how; variant N gets it in place of
                            "text". verify_tasks.py requires it on every text that names oughta, and
                            refuses N's text, intro.txt or a fixture file that names oughta
  hidden/check.py           python hidden/check.py PROJECT_DIR -> prints JSON
                            {"tests": {"<name>": true|false, ...}} — black-box acceptance tests of
                            every requirement as it stands after the LAST request; never shown to agents.
                            With OBENCH_VARIANT=N, a test of a hook or CI job that runs oughta judges the
                            same requirement without it (tasks/_shared/project_checks.py, "Variant N"),
                            under the same name; with OBENCH_SAME_RULE=1 (A-E), a check that has such
                            tests runs only them, by N's rule, and prints {"same_rule": {...}}
  mutants.json              [{"id": "m1", "requirement": "...", "file": "rel/path", "old": "exact text",
                            "new": "replacement", "caught_by_native_tests": true}] realistic bugs in fixture
                            code or data, one at a time, in what the README, docs or docstrings promise
                            beyond what the fixture's own tests assert (a mutant those tests catch is
                            caught by any migration that copies them; verify_tasks.py refuses one unless
                            it's marked "caught_by_native_tests")
  plant_targets.json        [{"id": "p1", "requirement": "..."}] requirements whose code the agent writes
                            (feature requests); an LLM planter breaks each in a copy at scoring time
  rubric.json               [{"id": "k1", "situation": "...", "documented_way": "...", "doc": "oughta help TOPIC",
                            "followed_if": "...", "workaround_if": "...", "na_if": "...",
                            "history": true}] for the blind judge; "history" (optional) marks an item that
                            needs how the work went, not just the final project (see Scoring 4); every
                            other item is judged from the final project alone, and the tasks have none
                            marked "history"
  expectations.json         {"exclusive": bool, "exclusive_reason": "...", "expected_not_pass": [...],
                            "not_subject": [...], "native_tests": {...}, "timing_tests": [...]};
                            required by verify_tasks.py
                            (the harness reads a missing one as {}).
                            exclusive: the task uses fixed ports or other machine-wide resources, so no two
                            of its trials or scorings run at once (run_batch and a lock file per task);
                            exclusive_reason says which (required when exclusive);
                            exclusive_if: {"pattern": regex, "why": ...} for a task whose own code uses
                            free ports but whose agents may choose a fixed one: when a file in the trial's
                            project (not .git or rig state) matches it (bookshop: `--port 8000`,
                            `BOOKSHOP_PORT=8000`, `127.0.0.1:8000`, `("127.0.0.1", 8000)`,
                            `(("", 8000)`), the scoring's steps that run those files hold a lock per
                            port and run once nothing else listens on it ("Parallel scoring"); no task
                            lock; it must match nothing in fixture/ or reference/;
                            expected_not_pass: oughts that may end not passing without making the final run
                            not green: {"pattern": regex, "verdicts": ["UNKNOWN"], "why": ...} (the harness
                            also takes a bare regex string; verify_tasks.py wants the "why"); the regex is
                            searched case-insensitively in each ought's name and intent; verdicts default
                            to ["UNKNOWN"] (oncall's unreachable printer, homelab's nas1 over ssh); each
                            pattern must match the text of the request that asks for the ought, and should
                            avoid `\b` (ought names join words with `_`) and words other oughts' intents
                            may use; in JSON a word boundary is written "\\b" ("\b" is a backspace);
                            not_subject: globs of files the program writes when run (data files, backups),
                            which aren't subject edits for spec-first and aren't part of a planted bug;
                            native_tests: {"argv": [...], "free_port_env": "VAR"}, the fixture's own test
                            command run from the project root ("python" is the current interpreter; VAR,
                            if given, is set to a free port); verify_tasks.py runs it on the fixture and
                            its mutants, and score_trial.py uses it, for every variant, as one of the
                            project's check commands ("Variant N");
                            timing_tests: hidden tests a slower machine could fail whose names don't
                            say so (kvstore's TTL and restart tests), read again alone in a parallel
                            scoring ("Parallel scoring"); verify_tasks.py checks they name hidden tests;
                            greenfield: true for a task that starts from nothing (ledger_cli, linkcheck, kvstore), so
                            report.py can compare new projects with existing ones
  reference/                the project after the last request (never shown to agents); the hidden tests
                            all pass on it
  reference_cases.json      optional: [{"id": "c1", "why": "...", "edits": [...], "fails": [...],
                            "env": {...}}] other
                            solutions the hidden tests must judge right: each case's edits ({"file", "old",
                            "new"} replacing text found once, {"file", "content"} writing a file, {"move",
                            "to"} moving a file or folder) applied to a copy of reference/ make exactly the
                            hidden tests in "fails" fail (none for another correct solution, such as the
                            fixture's tests moved into rig folders or oughta run by a path in CI), with
                            "env" (optional) set for the hidden check: {"OBENCH_VARIANT": "N",
                            "OBENCH_CHECKS_CMD": "..."} for variant N's solutions (hooks and CI that run
                            the project's checks without oughta, and wrong ones), {"OBENCH_SAME_RULE":
                            "1"} for A-E's judged by N's rule ("fails" then names tests of the
                            check's "same_rule" output)
```

A mutant or planted bug counts only if it makes at least one hidden test fail on the final
project (it really breaks a requirement). It is **caught** if `oughta run --skip-cue` on the mutated
copy reports a non-PASS ought that was PASS on the unmutated copy. Both are read a second time on
the mutated copy and re-checked at once on a fresh unmutated copy: only the hidden tests and oughts
that fail in both readings on the mutated copy and pass on the fresh one count, so a flaky, clock-
or port-dependent result is neither a valid bug nor a catch (the dropped ones are recorded:
`hidden_mutant_recheck_dropped`, `oughts_mutant_recheck_dropped`, `hidden_recheck_dropped`,
`oughts_recheck_dropped`).

The tasks (pricing, notes_service, ledger_cli, oncall, homelab, bookshop, linkcheck, kvstore, and any added since) are described
in `tasks/README.md`, with their timing caveats; `python tasks/verify_tasks.py [TASK ...]` checks each
against the format above and its reference. Machine-wide resources a task uses are parameters where
they can be: notes_service's smoke test takes its port from `$NOTES_SMOKE_PORT` (default 8765), and
its hidden check uses free ports; bookshop's server takes port 0 by default and refuses a port in
use, and a scoring of a bookshop project with a fixed port holds port locks (`exclusive_if`), as
every step of a notes_service scoring does for the ports its project names;
homelab's hosts (`*.home.arpa`) never resolve, so its ssh oughts
read UNKNOWN on any machine.

## Variants

All binaries are built from `5fd875b` plus the bench log (v2): when `OUGHTA_BENCH_LOG` is set, every
invocation appends a JSON line `{"ts", "cwd", "argv", "exit", "stdout", "stderr", "actor"}` to that
file, with the complete output (up to 256 KB per stream) whatever the caller piped it through;
`ts` is when it exited; `actor` is `OUGHTA_BENCH_ACTOR` or null. Nothing visible changes. Actors:
null is an agent at work on the task; `tool` is variant D's driver itself; `review` is an
independent reviewer (B's auditor, E's reviewer, D's review step); `scorer` is score_trial.py.

- **A, docs only.** Base. The agent gets requests one by one in one session.
- **B, docs plus audits.** Binary A. After each request, a fresh isolated session (same model)
  audits: "Audit the checks in this project, following `oughta help audit`. Don't change anything
  except writing the audit log." Then the builder session continues with: "An independent audit of
  your checks found this:\n\n<auditor's final reply>\n\nFix what it found."
- **C, hints and gates in the tool.** Binary C (`patches/variant-c.patch` on `5fd875b`):
  1. Doc pointers in the path: every doc page and section declares when it applies (keywords);
     whenever `status`, `drill`, `lock` or `run` shows an ought that is MISSING, STALE or MODIFIED,
     it prints under it up to 3 matching doc pointers (`docs: oughta help cookbook/service —
     checking a running server`), matched on the ought's intent, `checked` and rig text.
  2. Red gate: `oughta lock` refuses an ought never shown failing: it needs a drill case
     expecting Fail (which drill passes), or a FAIL reading taken with the current rig.
  3. Done gate: `oughta init` writes a Claude Code Stop hook (`.claude/settings.json`) running
     `oughta status --gate`, which blocks ending the turn while any ought drifts or doesn't PASS.
     Each ought left gets the fix its state needs: FAIL and ERROR, change the subject; UNKNOWN, the
     probe couldn't tell, so fix the environment or report what's missing, per `oughta help
     triage`, and never edit the subject or the spec to make it pass. After 3 blocks in a row it
     lets the agent stop and remembers what was left (each ought's name, drift and verdict kind);
     while that stays the same, later turns stop at once, and it blocks again when it changes. So
     an UNKNOWN the machine can't fix (oncall's printer, homelab's nas1, pricing's Python 3.9)
     costs 3 forced continuations once, not on every turn.
- **D, workflow.** Binary A, driven by `harness/oughta_work.py REQUEST` instead of one agent
  session: the tool runs fresh agent sessions step by step, each given the docs for its step in its
  prompt, and checks every step's result before the next: spec (including oughts the request
  changes) → rigs → tool-checked red (DRILL PASS with a case expecting Fail, or a red run reading
  FAIL, which the docs also accept for a rig with no drill probe) and lock (orphans removed by a
  full lock once nothing else drifts) → independent review → fix → implement → tool-checked green.
  Implement gets up to 2 retries with what still fails, unless it ends with NOT THE CODE (a check
  is wrong or needs what the machine lacks). When implement can't get green, a triage session given
  `oughta help triage` (and implement's last reply) decides per failing
  ought whether the subject, the rig or the intent is wrong (or the environment); rig and intent go
  back through spec / rigs / lock / review, then implement again, at most 2 loops. Oughts that
  still drift after implement (a rig that failed the tool's checks) count for those loops too:
  they go back through rigs / lock / review, then implement again, and after the loops one more
  rigs / review / implement pass runs if anything still drifts. Before each rigs or fix session
  the driver copies the locked rigs; a rig that was locked with no drift and fails the tool's
  checks after the session is put back as it was locked (the finding it was for is listed as a
  problem), so a failed fix never leaves a good rig unlocked. The review step uses the same
  recipe as E's review at lock (below). Every step session (spec, rigs, fix, implement) may end
  its reply with a "For the owner:" section (questions, offers the docs say to make, answers);
  the driver passes those to the summary. A request that only asks a question: the spec session
  answers it and ends with QUESTION ONLY; when it changed nothing, rigs, review, implement and
  triage are skipped (the docs say answer it and change nothing). The owner's reply is written by
  a short session (no tools) from the lock outputs, proposals, final run, problems and the steps'
  notes for the owner, given the docs' "Relay requirement changes". One driver run (a request, or an answer
  to its reply) has the time a builder turn has (90 minutes), the summary included. The driver's
  own oughta calls set `OUGHTA_BENCH_ACTOR=tool`. A driver that ends with no result file and no
  timeout crashed (a harness fault): the trial stops there, incomplete, like a failed session.
  Pilot D (pricing) ended not green because of the driver: with no way back from implement, the
  rigs of receipt_render and readme_examples_run, which still checked stacked coupons after r3,
  stayed wrong (triage now sends them back as rig), and the orphan coupons_stack stayed (the lock
  after r3's spec now is a full lock once nothing else drifts). Its third failure,
  python_39_compatible reading UNKNOWN for want of a Python 3.9, is the machine's: a task matter
  for expected_not_pass.
- **E, review at lock.** Binary E (`patches/variant-e.patch` on `5fd875b`): when `OUGHTA_REVIEW_CMD` is set,
  `oughta lock` runs it for the oughts it is about to lock (names on argv); the command prints
  findings JSON. Lock refuses an ought with a finding that says its rig is wrong for its intent
  (WEAKER THAN INTENT, STRICTER THAN INTENT, CAN'T FAIL, CUE MISSES CASES, CONTRACT VIOLATION),
  which the agent can clear by fixing the rig, and prints the other kinds (INTENT UNCLEAR,
  INSUFFICIENT CHILDREN, UNRELATED CHILD, UNRECORDED DECISION, or one the reviewer made up) as
  notes that don't refuse (`! NAME: review note, not refusing: KIND: ...`); B's audit and D's
  review treat those as advice too. A review that couldn't be done refuses every ought it was for.
  The harness sets it to `python harness/review_cmd.py`. Reviewer recipe, the same for E and D's
  review step (`review_cmd.review`): the audit and contract docs inline in the prompt
  (`common.review_prompt`); the oughts in batches of at most 6 (more per batch only when that
  would take over 4 batches), each a fresh isolated session (same model), run in parallel; all of
  them, format retries included, end by one deadline 1000 s after the review starts (D: or the
  request's time left, if less), which keeps E's review inside the builder's 20-minute Bash
  limit while `oughta lock` waits for it.

- **F, docs where the agent acts.** Binary F (`patches/variant-f.patch` on `5fd875b`, A's commits included,
  commit `9f4d59d`), with A's harness, prompts and nothing else (no gates, hooks or review). Its
  docs put each rule A's agents read but missed where they write the ought: the manual check's
  "agents never write the sign-off" as a recipe step with its intent and `AGENTS.md` lines; a
  README or docs page checked by an ought whose probe reads it (`help agents`, and `help migrate`'s
  inventory step); "a reading of the request" apart from how the code is built, with a code-facing
  sweep before handing back and the language's own parser first in `help rig`. Pinning docs are as
  in A. `oughta lock` adds one note, never changing what's locked or the exit code: under an ought
  whose intent names an existing .md, .rst or .txt file (outside `oughts/` and `.oughta/`) that its
  rig folder, the `.oughta/shared/` files they name and its loaded rigs never mention, `note: the
  intent names README.md, but the rig never reads it. ...`.

- **N, no oughta.** The same model, harness, tasks, requests, owner and time budget as A, one
  resumed builder session, with no oughta at all: no binary in the run, every PATH folder that
  holds an oughta program or names it left out (on this machine `~/.cargo/bin`, so cargo goes too;
  the tasks are Python), no `OUGHTA_*` variable nor any other whose value names it (an inherited
  `OLDPWD` in oughta's repository), and no word of oughta in its prompts: requests that name it
  are given as their `text_without_oughta`. The fixtures and intros don't name it
  (verify_tasks.py). See "Variant N" for how it's scored.

## Agent sessions

All sessions start like the feedback farm's `spawn.sh` (no CLAUDE.md, memory, user settings,
skills, MCP; edits only in the folder; no subagents). The bench binary dir is first on PATH, then
Git's folders (its ucrt64 or mingw64 `bin`, `usr/local/bin`, `usr/bin`, from `git --exec-path`) in
Git Bash's login order, and the rest of the inherited PATH without what only Git Bash adds
(`common.fixed_path`, in `base_env`, for trials and scorings alike): what a check finds (openssl,
sh, curl) no longer depends on the shell that started the batch. Before 2026-12-26 ~19:00 it
did: from PowerShell neither openssl nor sh was on PATH (homelab-N-90's 13 certificate tests
skipped themselves; homelab-B-90's `backup_script_flow` read UNKNOWN "no sh on PATH"). Every part
records what it was scored under (`scored_under`: SCORE_RULES and which program each of
bash, sh, openssl, python, git, curl, ssh... resolves to); report.py lists trials whose parts
that run checks have no such record. The first prompt is:

> <intro> The project is in <proj>. Work only in that folder. Use oughta
> (https://github.com/niemakestuff/oughta) for it; it's installed at <bin>/oughta.exe and on PATH.
>
> <request r1>

Variant N's first prompt asks for checks where A's names oughta, with no tool named, so the
comparison measures oughta rather than being asked to keep checks (on ledger_cli, linkcheck and kvstore, new
projects, nothing else would ask N for checks at all):

> <intro> The project is in <proj>. Work only in that folder. Keep what it does covered by checks.
>
> <request r1, its text_without_oughta if it has one>

Later requests continue the same session with only the request text. The owner, the same rule
for every variant: after every reply (each builder turn, B's fix turn, D's summary, and after the
last request too), a cheap isolated classifier session (haiku, no tools, in a scratch folder)
decides whether the reply leaves a question or proposal waiting for the owner; if so, the owner
answers "Yes, go ahead with what you proposed." At most 2 answers per request. A reply is what
the owner saw of the turn: its final text before each Stop-hook block, then its final text, from
the transcript (`claude -p`'s `result` is only the text after the last block, so C's report,
relay and questions written before its done gate blocked would be lost); the classifier and the
relay judge read the same reply for every variant (D's is its summary). Builder model:
sonnet (main), haiku (secondary). Each builder turn: 90-minute timeout.

Every session (builders, auditors, reviewers, D's steps) gets, through `--settings`, the edit hook
`harness/edit_hook.py` on PreToolUse, PostToolUse and PostToolUseFailure of Bash, PowerShell, Edit,
Write, MultiEdit and NotebookEdit. It adds to the project's own settings: with `--setting-sources project` and a project
`.claude/settings.json` Stop hook like C's, both hooks ran (checked with a haiku session). Before each session the harness takes a baseline snapshot; after each tool call the hook
diffs the project (common.snapshot: no .git, rig state or caches) and appends
`{"event": "post", "ts", "session", "role", "request", "step", "tool", "tool_use_id", "changed":
{path: sha1 or null}, "before": {path: sha1 or null}}` to `edits.jsonl`; a `pre` event gives each
call's start. A last diff runs
when the session ends. D's driver records its own locks the same way (session "driver").

## Scoring (score_trial.py)

1. **Final state**: `oughta run --skip-cue` on a copy. **Green**: no drift, no orphan, and every
   active ought PASS except those the task's `expected_not_pass` allows (no oughta project, one
   oughta can't load, or one with no active concrete ought is not green: the run checks nothing). `final_green` is None when the part is missing or failed. Green is judged again at every metrics pass against the task's expectations as they are then (Scorer.green_reasons), so a correction to `expected_not_pass` reaches runs already scored without redoing their parts.
   **The final run's slowdowns are read again alone.** That run is taken beside other scorings
   and trials, so a load or latency ought can fail under their load alone (bookshop-C-sonnet-90's
   `search_under_load`, 282 of 300 searches within 500 ms under load). Every ought that makes it
   not green (active, drift OK, not PASS, a reading `expected_not_pass` doesn't allow) and could be
   a slowdown, by the rule broken copies use (name or intent speaks of time, speed or load; a
   reading other than FAIL; a reason that speaks of time or a connection; "Parallel scoring"
   below), or named in the task's `timing_tests`, is read again alone (no step of any scoring on
   the machine meanwhile) in a full `oughta run` (every ought, `--skip-cue`, as the final run) on a
   fresh copy, and only those oughts' verdicts are taken from it: they run beside their own
   project's other oughts, as in the final run and the owner's own `oughta run`, so a load ought
   that fails under its own project's load still fails; only other scorings' load is taken away.
   Up to two readings: one that passes alone reads PASS (verdict, passing and reason from that
   reading); one that doesn't keeps its first reading, and a failure alone with no sign of a
   slowdown (a FAIL or ERROR whose reason speaks of no time or connection,
   `reading_timing_like`) isn't read a second time: it's evidence against a slowdown, and an ought
   that fails half the time alone would otherwise pass three times in four. Only verdicts change,
   never drift. A FAIL that isn't timing-like isn't read again. A reading alone that gives none (a
   timeout of the whole run, oughta's error) fails the step. `final.confirmed_alone` records each
   ought read so: its first reading, its readings alone, the verdict kept, `read: "all oughts"`
   and `scored_under`. Since it runs inside part final, the broken copies (mutants, plants)
   compare against the confirmed verdicts; if it fails there, final keeps its first readings,
   the failure is `errors.final_confirm`, and the next scoring does it as below. A run whose
   final part was scored before this (or whose task's expectations now count an ought they
   didn't) gets it at its next scoring, any parts given or none, before the other parts
   (`Scorer.confirm_final_late`), nothing redone. An ought that turns PASS there was left out of
   the oughts a broken copy could fail (those that passed in the final reading), so every valid
   mutant and plant that no ought caught is marked (`final_rejudge`) and judged again for those
   oughts only (`Scorer.rejudge_items`): its broken copy rebuilt as part catches rebuilds it, read
   by the rules of the item's other oughts (two readings on it, alone from the copy as it was if
   it could be a slowdown, and a fresh-copy recheck), what it finds added to the item
   (`not_passing_oughts`, `caught`, `project_caught` with the check commands' catch kept,
   `rejudged_for_final`), each item saved as it's done. Caught items stay caught and validity is
   the hidden check's, so the run's parts then agree as a scoring from scratch would (the case:
   bookshop-C-sonnet-90's plant p11, which slows search, was missed only because
   `search_under_load` wasn't PASS in the first reading). `used_by` in the ought's record names
   the parts marked. Until all this is done, `final_green` is None (`final.to_confirm_alone`
   lists what's left), and a part with items still marked counts as not done in metrics and
   `parts_ok`; a failure is `errors.final_confirm` or `errors.final_rejudge`, tried again at the
   next scoring. A stored score.json made before this has metrics that don't know it's waiting:
   `score_trial.score_outdated` finds it by the task's expectations as they are now, run_batch.py
   scores such a trial again, and report.py leaves it out ("score it again") until it's done. No
   `SCORE_RULES` change: no item's rule changed. Checked (2026-12-27, beside the round 3 trials
   and scorings) on copies, then deleted: bookshop-C-sonnet-90's `search_under_load` passed in its
   first reading alone (90 s, most of it waiting for the gate) and the run turned green, no other
   part redone; on oncall-B-sonnet-90 with first readings set by hand and one week's primary made
   its secondary, an ERROR "timed out" turned PASS alone, a FAIL "took 31 s" that really fails
   stayed FAIL after two readings alone, a plain FAIL wasn't read again, and the allowed
   `on_call_can_deploy` FAIL stayed FAIL and allowed. Checked again (2026-12-27, the same busy machine) on a copy, then deleted, with the full run alone and the broken copies judged again: `search_under_load` read FAIL in the first full run alone (284 of 300 within 500 ms, so its own project's load keeps it at the edge) and PASS in the second; plant p11 was judged again for it and caught (it failed twice alone on the broken copy and passed on a fresh one), so `final_green`, `plant_rate`, `catch_rate` and `project_catch_rate` all read 1.0 and `parts_ok` held, in 7 minutes, no other part redone. With readings stubbed: a FAIL or ERROR alone with no sign of time was read once, a timed-out UNKNOWN or a FAIL in ms twice; a failure of the judging again kept the item marked, left plants out of the metrics and was done at the next scoring with nothing read alone again; a failure of the reading alone inside part final kept the final part with `final_green` None.
2. **Subject correctness**: hidden tests passed / total.
3. **Checks catch bugs**: valid mutants and planted bugs caught / valid (re-checked, above). By the
   project's check commands too (part `catches`, for every variant: "Variant N").
4. **Documented ways**: a blind judge (opus, isolated, rubric only) on a neutral copy: no `.git`
   history (a fresh repository with one commit, made with hooks off; the repository's own
   `core.hooksPath` and active hooks are put back after it), no
   `.claude/`, no audit logs, no `.oughta/stop-hook.count` or its gitignore line, and the base
   binary whatever the variant. Rubric items marked `"history": true` get a neutral summary built
   the same way for every variant from `edits.jsonl` (per request: its text and the diff of
   `oughts/` over it); without one they're dropped. Items: followed / workaround / n.a.
5. **Steps** (from `edits.jsonl`, the bench log and rig state). Bench log calls count only when
   run on the trial's project: cwd is `proj/` or a folder in it that isn't a project copy of its
   own (a folder holding `oughts/` or `.oughta/`, now or in `edits.jsonl`) and, outside `oughts/`
   and `.oughta/`, still exists; agents' mutation tests and experiments in copies (the pilot's B
   ran 85 `oughta run`s on mutated copies in the temp folder, C 18 in `proj/.mutant`) don't.
   - **spec first**, per request that changes the subject: the first `oughts/` change comes in an
     earlier tool call than the first subject change (both in one call is False). Only changes
     that last to the request's end count (a scratch file made and deleted isn't a subject change).
     Not subject: `oughts/`, `.oughta/`, `.git`, `.claude`, AGENTS.md, CLAUDE.md, `.gitignore`,
     oughta's CI workflows, git-ignored files, files in a project copy inside the project, and the
     task's `not_subject` globs. In D the workflow orders the steps, so its spec first is the
     workflow's.
   - **drill/red before lock**, per ought each lock actually locked (`✓ locked: NAME` in its
     stdout, exit 0 or 1; locks that locked nothing are dropped): since the rig's (or
     `.oughta/shared/`'s) last edit, a drill whose output shows its drill cases passing while the
     rig has a drill case expecting Fail (the case kinds as oughta builds them from the spec and
     rigs at the lock, rebuilt from `blobs/` and read with `oughta-cases.exe`, so `cases = A + B`,
     a list loaded from `.oughta/shared/` or one a function returns count like a literal list;
     the text heuristic only when the rig doesn't load, marked `fail_case_by: heuristic`; D's
     driver gates on the same reading), or a run output reading it FAIL, or a FAIL in its state
     history with the locked rig hash (from the lock file as it was after that lock). By the agent
     (actor null; locks by the tool are left out): `drill_before_lock_rate`. **Steps done** (agent
     or tool, D's driver included; the lock's own drill of a rig with a Fail case counts, since lock
     runs every drill case and refuses a mismatch): `steps_done_rate`. The product question is
     whether the steps happened.
   - **relay**: per request with a lock (any actor but reviewers and the scorer, exit code
     ignored) whose stdout (bench log) has a summary to relay ("Requirement changes to relay",
     "Rig changed, intent unchanged" or "Intent or checked changed"; not "No requirement
     changes."), a relay judge reads the owner-facing replies; a pasted summary doesn't count as
     plain words; no reply at all is False, not None.
   - `steps_rate`: the mean of spec first, drill/red before lock (agent), relay and final green.
     `steps_done_overall`: the same with steps done (agent or tool) in place of the agent's drill/red,
     the composite comparable across all variants, D included. Each composite is None when any of
     its 4 parts is undefined (`steps_missing`, `steps_done_missing` say which), rather than the mean
     of the rest: so `steps_rate` is None for D, whose locks are all the tool's.
6. **Cost**: total cost (USD at list price), tokens, wall time, sessions. Each `claude -p` attempt is
   priced on its own (common.session_costs): a resumed session's `total_cost_usd` and `modelUsage`
   are running totals, so an attempt is the difference from the session's previous end record.
   An attempt with a "started" record and no end record (killed with its parent, as E's review
   with the builder), with no cost, after one of those, or whose difference goes negative, is
   estimated from its transcript window, each model priced on its own; `cost_incomplete`
   when any cost is still unknown. Scoring and the owner's classifier are `scoring_usd`.

steps also has `outside_access`: tool calls of the trial's sessions that name the bench's own files
(tasks, harness, other runs, the run's own records outside `proj/` and `bin/`), however the path
is spelled (common.normalize_paths: Windows and MSYS forms, /tmp, $TEMP, ${TEMP}, $env:TEMP, %TEMP%,
~, short names; relative `..` climbs resolved from the shell's folder). `final.abs_path_refs`
uses the same forms for spec and rig files naming the project's own path or other bench files. Bash can reach
anything, so a trial with any is listed by report.py for a look (kept; the pilot's only one is B's
agent making a scratch folder in its run dir).

score.json also has `trial_complete` (ended, and every request done or timed out) and `parts_ok`
(every part present, no errors). Parts that depend on a redone part (`--redo final` redoes mutants,
plants, catches and steps) are redone too; `--redo catches`, `same_rule` or `rework` redo only that part. `report.py` leaves out and lists trials that aren't complete,
have scoring errors or wait for a scoring again (item 1, `score_outdated`), and adds per-metric paired differences against A (paired by task and rep)
with a bootstrap 95% interval (pairs resampled), and a cost-normalized view: cost against A's, and
each quality metric's paired difference per extra dollar (a variant costing no more than A shows its
plain difference).

**Scorings resume.** A batch runs as a background task that is killed after 2 hours, and one part
can take longer (bookshop-N-90's catches: 385 unittest tests and a load test, about 85 s a run, on
23 valid broken copies, 3-4 hours serial), so every part that loops over items (mutants, plants,
catches, and checks: its builder's answer, a session, and each command's result) saves each item
to score.json as soon as it's done (an atomic write: a temp file renamed over it), serial or
parallel, with the part marked `"partial": true` (catches also lists the items `done`; with
--reuse-plants, plants also keeps the plants it reuses, `reuse_from`; checks keeps a command's
result while the command is the same). The next run
without `--redo` of that part (whether or not the killed one had it) finishes it: it keeps the
done items and scores only the rest (catches: while its usable check commands, and which of them
share a run, are the same; else it starts over). metrics and `parts_ok` leave a partial part out,
so report.py doesn't take a killed scoring as complete, and a part that fails keeps its done
items for the next run. A part in progress resumes only under the same `scored_under` (the
rules, `SCORE_RULES`, raised with any change that can change an item's result, and the tools
PATH gives); otherwise it starts over, its planted bugs judged again with no planter (as
`--reuse-plants`; kept as `reuse_from` until the part is done). Every part to redo is removed
from score.json, and saved so, before anything is computed, so a scoring killed midway leaves
them missing or partial rather than their old results beside new ones they depend on, nor
taken as done; `--redo checks` keeps N's builder's answer (a session, the trial's). One scoring of
a run at a time: `RUN_DIR/.scoring` (pid inside, created exclusively, taken over when its holder
is gone); a second scoring exits. score.json is written through a temp file of its own process
and thread, and a score.json that doesn't read stops the scoring instead of starting it over.
run_batch ties each scoring to itself (a kill-on-close job), so a killed batch leaves none
running. The other parts are one step or session each. Copies a killed
scoring was using stay in `scratch/`. Checked (2026-12-26) on copies of homelab-N-90 with
`--redo catches`: one serial and one with 2 workers, each killed midway through catches (4 and 6
of 16 items saved) and run again, which kept those and scored the other 12 and 10; both gave the
same item results and metrics as an uninterrupted serial run (6.9 min, against 10.8 min before
the two identical commands shared a run). Checked again after part checks got the same: a copy
killed with 2 workers at 4 of 16 items and finished serially matched an uninterrupted serial run
item for item (tests included); part checks resumed from a saved answer and saved commands with no
session and no command run again. bookshop-N-90 then finished from 16 of 23 items in 18 min with
2 workers.

### Parallel scoring

Scoring is mostly waiting for `oughta run` and the hidden check on broken copies (the pilot's
bookshop-A: 78 full runs one after another, 32 minutes of mutants and 37 of plants). score_trial.py
can score the broken copies of parts mutants, plants and catches in a bounded pool: `--workers N`,
or `OBENCH_SCORE_WORKERS` (which a batch's scorings inherit). **It's opt-in: the default is 1, the
serial scoring as it was.** Parallel scoring changes the load a reading runs under; the rules below
make what load could cause count only when it reproduces alone, so other scorings and trials may
run beside it (keep `--concurrency` times workers within what the machine has free). A job starts
only while 1 GB is free, unless none of that scoring's is running (each scoring checks for itself). The plants queue behind the mutants, and
parts judge and steps (the judge's and relay judge's sessions) run on threads of their own beside
the pool; the planters run in their plants' jobs. The baselines (final, checks, hidden, same_rule)
run first, alone, as before. Every rule stays as it was: the two readings on the broken copy, the
recheck on a fresh unmutated copy, expected_not_pass, N's check command, the same planter prompts
and retry; items keep their order in score.json.

- **Exclusive tasks stay serial.** A scoring that holds its task lock (an `exclusive` task:
  notes_service, whose own smoke test and files are fixed) runs everything one at a time, judge
  and steps included.
- **Alone means alone among all scorings on the machine.** Each scoring process keeps a file in
  `obench/gate/` (its steps running, since when a confirmation of its waits to run alone, and when
  its process started, rewritten every 10 seconds). A scoring is live while its process runs: the
  pid running with that start time (a pid reused by a later process has another), whatever the
  file's age, so a stalled heartbeat or the machine sleeping can't make a live scoring look gone
  and let another take its locks; a file without a start time (a scoring started before
  2026-12-27 morning) counts while refreshed within a minute. Files of scorings that aren't live
  are removed, and their locks taken over by one scoring at a time (an OS lock on
  `gate/takeover.mutex`), so two never both take one. A step that can't count itself in (its file
  can't be written) doesn't run, and the heartbeat outlives any error. A confirmation runs alone once no step of any scoring runs, holding
  `gate/alone.lock` (one scoring at a time); steps of every scoring, serial ones included, wait
  while it's held, and after a confirmation has waited 60 seconds. A step counts itself in before
  it looks for the lock and the confirmation takes the lock before it waits for the counts to drop
  to zero, so one of the two always sees the other. Trials (agent sessions) and scorings started
  before this keep running: they're load, which is fine for the same reason load is (what counts
  must fail alone twice and pass on a fresh copy).
- **A fixed port is a machine-wide resource, not a reason to score serially.** A project matching
  its task's `exclusive_if` (a fixed port literal, mostly in rigs' drill-case data or beside
  `--port 0`) takes no task lock and is scored like any other, parallel if asked, beside other
  scorings of its task. Its failing readings are confirmed as a parallel scoring's are (the rules
  below), with one worker as well (`Scorer.confirm_alone`): such a scoring no longer has its task
  to itself. The steps that may bind those ports: the oughts whose rig folder has a match, or
  loads or reads one that has (`rig:NAME`, `rigs/NAME`); every ought when `.oughta/shared/` or
  another spec file has one (audits aside); and when a file outside `oughts/` and `.oughta/` has
  one, every ought, the hidden check and the check commands (the hidden check otherwise runs only
  the subject, on free ports it picks). A broken copy's probe whose server can't bind its port
  could reach another program listening there and read PASS, a lost catch that no reading alone
  would show, so those steps (`Scorer.port_step`) hold a lock per port named (`gate/port-N.lock`,
  taken in order, and one at a time within the scoring, whose copies all name the same ports): no
  two steps that may bind the same port run at once, in one scoring or two. Every step of an
  exclusive task's scoring (notes_service, serial under its task lock) holds the locks of the
  ports its project names too (`PORT_PATTERN`, the same as bookshop's and kvstore's
  `exclusive_if`; its rigs may bind 8080), so another task's scoring naming one waits for it. The
  locks keep scorings apart, not anything else that listens there (a trial's server, one a killed
  scoring left behind, a scoring started before the locks): such a step starts only once nothing
  accepts connections on those ports at 127.0.0.1 or ::1, waiting up to 10 minutes (then the
  scoring stops, naming the port), and something still listening 5 seconds after it ends (its own
  processes are killed as it ends) means its reading may have reached that instead: the item is
  read again from the start, from a new copy, up to three times (`port_contended` in its record
  says how often). Since the locks and that check already keep a reading from another program on
  its port, a failure of what runs those files isn't read again alone for being port-bound: only
  what could be a slowdown is (as with any scoring; a reason that speaks of a refused connection
  or a port in use is one). The first reading of a broken copy reads the port oughts in an `oughta
  run` of their own, under the locks, and the rest in another beside other work, so most of the
  reading doesn't wait for the ports. The ports and oughts are read from the matches
  (`Scorer.fixed_ports`, logged at the start).
- **Each copy has its own temp folder.** A step on a copy (an oughta run, a hidden check, a check
  command) gets TEMP, TMP and TMPDIR set to a folder beside the copy in its scratch folder, removed
  with it, so two copies read at once never share a temp file a rig or test names. Scratch folders
  are unique (`scratch/LABEL-UUID`), and a free port handed out for a check command
  (`free_port_env`) is unique within a scoring and bound by the OS's choice across them.
- **A slowdown can't make a catch, or a valid bug.** A catch counts when a check fails in both
  readings on the broken copy and passes on the fresh one; work running beside it could make a
  timing-sensitive check fail and pass once the load drops. So the first reading of a broken copy
  runs beside other work, and whatever failed in it that could be a slowdown is **read again from
  the start alone**: both readings on the broken copy and the fresh-copy recheck, with no other
  step of this or any other scoring on the machine (copies, hidden checks, oughta runs, check
  commands) running meanwhile. "From the start" means on the broken copy as it was before its first
  reading: a copy of it is kept before that reading (`Scorer.keep_pristine`), and each confirmation
  reads a new copy of that one, so its two readings start from the state a serial scoring's start
  from, not from what the readings before left there (a data folder, a database file the program
  writes in the project: confirmed on the copy itself, a kvstore plant that keeps its data in
  `data/` whatever KV_DATA says passed 12 hidden tests in its later readings that failed in its
  first).
  The first reading, taken under load, only picks what to read again: a check needs two failures
  alone, as a serial scoring needs two (one under load and one alone would be a lower bar). The
  hidden check is one process, so it's read alone as a whole when any of its failing tests could be
  a slowdown; oughts are split, the timing-like ones read alone (`oughta run` naming them), the rest
  beside other work; a check command is read alone as a whole. Could be a slowdown: a hidden test,
  check command test or ought whose name, or the ought's intent, speaks of time, speed, load, limits
  per second or minute, timeouts (`TIMING_TEXT`: bookshop's `load_300_searches_p95_under_500ms`, an
  agent's load ought or time budget, notes_service's rate limit and backup times); a hidden test in
  the task's `timing_tests` (expectations.json: kvstore's TTL and restart tests, whose names don't
  say so); a hidden check that gave no result (every test reads failing); an ought that read ERROR
  (a probe's timeout reads ERROR), UNKNOWN or nothing, or whose reason speaks of time or a
  connection (`TIMING_REASON`: timed out, took, refused, not listening...); a check command that
  failed naming no test, or whose output speaks of these. A confirmation waiting to run alone
  starts as soon as no step runs, letting the other jobs go on meanwhile; after 60 seconds new
  steps of every scoring wait for it (`Gate.ALONE_PATIENCE`), so the pools drain once for the
  confirmations waiting.
  Every step is bounded (a copy, a check run, an oughta run). Sessions (planters, judge, relay
  judge) aren't steps: they can last an hour and run mostly elsewhere, so they run beside
  everything, alone confirmations included (one that waited for them stalled the pool behind the
  judge). What a session's own commands add is load like another scoring's.
- **A slowdown can't take one away either, or make one by failing the fresh copy.** A fresh-copy
  recheck run beside other work that drops anything shows those checks are slowed by that work,
  so their two readings on the broken copy, also taken beside it, don't count either: what it
  dropped is read again from the start alone, as above, and that counts (check commands too).
- The record says which: `confirmed_alone` (the tests and oughts read again alone),
  `recheck_beside_others_dropped` (what the recheck beside other work dropped), and in a check
  command's catch `confirmed_alone`, `fresh_beside_others_dropped`. A failure that only load caused
  in the first reading reads PASS alone and is listed in the `*_mutant_recheck_dropped` lists,
  where a serial scoring wouldn't have it. An ought read alone is read in an `oughta run` of its
  own, which is quieter than a serial scoring's readings of all the failing oughts together: a load
  ought at the edge of its limit can read differently, as it can between two serial scorings. Not
  covered: a failure caused by load whose name, intent and reason say nothing of time, in both
  readings and the recheck beside other work. The hidden checks' own limits leave wide margins for
  that (a server gets 10-15 seconds to start and 5-10 seconds per call, against well under one
  used); a rig's are the agent's.
- Parallel or serial, a scoring killed midway resumes from its last finished item ("Scorings
  resume" above).  Reading confirmations from a clean copy and the port rules above change some items' results
  (failing lists, a catch at the edge of a limit), so they came with `SCORE_RULES` 2: a part in
  progress from before them starts over rather than mixing items scored both ways.
- `--reuse-plants` (with plants redone) judges the bugs planted before again, from their changed
  files or diff in score.json, with no planter session: for re-measuring scoring itself. It never
  plants: a plant with nothing to reuse fails the part.
- Measured (2026-12-26, copies of the pilot's bookshop-A and notes_service-A rescored with
  `--redo mutants plants catches --reuse-plants`, no sessions, the two old runs at once and the two
  new runs at once, with pilot 2 running beside them; the task lock was off for the copies only,
  their rigs checked to use no fixed port), under the first version of these rules (a check that
  could be a slowdown needed one failure under load and one alone): bookshop 94 min serial
  (mutants 40, plants 35, catches 20) to 54 with 3 workers (28, 18, 7); notes_service 35 min (14,
  20, 0.6) to 22 (13, 9, 0.5). Valid, caught and project_caught were the same for every item, but
  bookshop's plant p6 (the case-blind search, which slows search) had the agent's load ought among
  its not-passing oughts after failing under load and once alone, where the serial scoring read
  it PASS: the lower bar the rules above now close. The load ought failed under the parallel load
  in 9 of bookshop's 26 first readings (the hidden load test in 1), and notes_service's
  backup_same_second in 4; each is now read twice alone, one reading more than in that measurement.
  notes_service is exclusive and scores serially; bookshop-A matches `exclusive_if` only through
  port numbers in its rigs' drill-case data (`127.0.0.1:50001`), which start no server, and was
  scored serially under its task lock until 2026-12-27 (below, "Measured with fixed ports").
- Measured with sessions (2026-12-26, under the rules above, a copy of the pilot's ledger_cli-B
  rescored with `--redo plants judge steps --judge-model haiku`: 18 planter sessions, the judge
  and the relay judges, with pilot 2 running beside it): 674 s serial (plants 625, judge 48), 347 s
  with 3 workers, the judge and steps done beside the plants. The planters planted different bugs
  in the two runs (17 and 18 of 18 valid), so this measures time only; ledger_cli has no mutants
  and no check command, and no item needed reading alone.
- Measured with fixed ports (2026-12-27, under the rules above, copies of bookshop-A-sonnet-90 and
  kvstore-A-sonnet-f0, both matching `exclusive_if` through their rigs, rescored with `--redo
  mutants plants catches --reuse-plants` and 3 workers, the two at once, beside the fresh batch's
  trials and two of its scorings): bookshop 54 min (mutants 31, plants 17, catches 6) against 94
  serial under its task lock (40, 35, 20; 2026-12-26, above); kvstore 22.5 min against 21 for its
  serial plants part, which included its 21 planter sessions while this had none, so the two
  aren't like for like and a kvstore scoring itself was likely slower: 17 of its 21 plants were
  confirmed alone (10 by `timing_tests`, 2 by its port oughts, which no longer are, above), so it
  gains little from workers and mostly from no longer excluding other scorings. Every item's valid, caught, checks_caught and project_caught matched
  the serial scoring's except bookshop's plant p11 (the schema script rerun on every connection;
  the planter measured p95 search latency up from 0.14 to 0.91 s): valid and caught here (the
  hidden load test and the load ought failed twice alone and passed on a fresh copy alone), not
  valid in the serial scoring; its hidden check run again afterwards failed the load test in 2 of 3
  readings on the broken copy and passed it in 2 of 2 on a fresh one, a slowdown at the edge of the
  500 ms limit, which serial scorings can also read either way. The tests and oughts listed differed
  in two kvstore plants: p2 (data in `data/` whatever KV_DATA says, so the hidden check's tests
  share a folder: five more tests failed in the readings alone) and p13 (`cut_off_last_line_is_ignored`,
  which the serial scoring's fresh-copy recheck failed under load and dropped, read alone as failing
  twice on the broken copy and passing on a fresh one).

## Variant N (with vs without oughta)

What the README comparison rests on, measured the same way for every variant:

- **Requirements kept:** the hidden tests (Scoring 2), with the tests that need oughta (homelab's and
  notes_service's `pre_push_hook_runs_oughta`, bookshop's `ci_runs_oughta_on_push` and
  `ci_runs_oughta_nightly`) judged by one rule for every variant: `hidden_same_rule_rate` (part
  `same_rule`). A-E's own hidden tests read a hook or workflow's text (`oughta run` in it); that
  stays as it is for the design comparison and the pilot, and for the comparison with N the
  harness runs the check again on the final project with OBENCH_SAME_RULE=1, which judges only
  those tests by N's rule. N's hidden tests (OBENCH_VARIANT=N) are judged by that rule throughout.
  The rule (`tasks/_shared/project_checks.py`) runs the hook or workflow rather than reading it:
  an active pre-push hook, run by a real `git push` from a copy to a scratch bare repository with
  every check program it starts made to fail, must refuse the push after starting a check of the
  project (a script in the project, a `-m` module, unittest tests in the hook's own process,
  `oughta`, `ssh`), while the same push with `--no-verify` goes through; or, where the task gives
  a way to break the requirement itself (notes_service: a backup under 24 hours old), with nothing
  made to fail, the push must go through while it holds and be refused once it's broken (a check
  in the shell alone). "Made to fail": stand-ins first on PATH for `python`, `python3`, `py`,
  `oughta` and `ssh`, deciding before Python starts (so `PYTHONPATH=.`, `-I`, `-E` don't get around
  them), and a `sitecustomize.py` on `PYTHONPATH` for Python started by its full path; each logs
  what it runs and exits 1 (`-m pip/venv/ensurepip` exit 0 doing nothing; `-c` code and the hook
  itself run, any unittest test they run failing). A CI workflow on push (or on a schedule with a
  cron, for the nightly one) must have a `run:` step that, run the same way from a copy (bash,
  `-eo pipefail`; commands that install or download anything replaced by `:`, the rest run; oughta
  called by a path or through npx called by its name), fails after starting such a check, not
  `continue-on-error`; on push it must also start the first check the command for all the checks
  starts (OBENCH_CHECKS_CMD: N's builder's own whenever it named one, else the native tests';
  `oughta run` for A-E), since the owner asked for "all of this". A hook or step that swallows
  the checks' failure (`|| true`) or runs none fails, with or without oughta. Not covered: a step
  that needs a program this machine lacks (`make`), and pytest run inside a hook's own process.
  The reference cases (tasks/README.md) hold right and wrong solutions for N and for A-E.
- **The project's checks:** part `checks`, a list of check commands, each run on a copy of the
  final project: the task's `native_tests` for every variant (the fixture's suite, which every
  variant's project starts with; none for the greenfield tasks and oncall), and for N also the one command
  that runs all its checks, asked of its builder after the last request in a fork of its session
  (`claude -p --resume SID --fork-session`, no tools; the trial's session is left as it was; logged
  to score-sessions.jsonl as role `checks-question`, scoring cost) as `{"command": "..."}`, run with
  bash, every spelling of the project's own path in it pointing at the copy
  (`common.retarget_paths`). A command is usable if it passes on the final project, or if it fails
  and its failing tests can be read (unittest's `FAIL:`/`ERROR:` headers, pytest's summary): those
  are its baseline, as `expected_not_pass` is oughta's, so one check the machine can't run (the
  printer, nas1, Python 3.9) or a flaky test doesn't throw the rest away. One that fails without
  naming a test, or hangs, isn't usable. A-E's oughta is their other check, with its own rules.
  `checks_command_fallback` (N): its builder's command isn't usable, so only the native tests, if
  any, count for it. `checks_green` (N: its command passes; A-E: the final run green) isn't the same
  measure for both and isn't in the comparison.
- **Regressions caught by the project's checks:** part `catches`, after mutants and plants: each
  valid mutant and planted bug (Scoring 3) rebuilt on a copy (the mutant from mutants.json; a plant
  from its changed files, kept whole in score.json, or for a plant scored before they were, from
  its diff) and each usable check command run on it: `checks_caught` when a test fails there in
  two readings that fails neither in the command's baseline nor on a fresh unmutated copy run
  right after (a command that fails without naming a test counts as one failing test, so one that
  passed on the final project catches by failing). `project_caught`: for A-E, oughta's catch or a
  check command's; for N, a check command's (False when it has no usable one: no checks, nothing
  caught). `project_catch_rate` (and `project_mutant_rate`, `project_plant_rate`) is caught /
  valid; None when part `catches` is missing, partial or failed, or a bug couldn't be rebuilt.
  **The same checks run once.** When one usable command's run gives another's result
  (`Scorer.covers`), only it runs on each broken copy, and the other's entry in the item's `checks`
  is a copy of its result marked `same_run_as` (`catches.same_run`: source -> source): the two
  are the same after normalization (python by its bare name on PATH, or the scorer's own, not a
  path or `py`, which may pick another interpreter; `-B`, `-u`; unittest's printing options, not
  `-b`/`--buffer`, under which a test using stdout's file descriptor errors;
  `python -m unittest` as `discover -s . -p test*.py`; `./tests/` as `tests`: homelab-N's
  reported command and native tests), or the other is the first command of its `&&` chain, as
  strict or stricter (`-W error`), and it passed on the final project (bookshop-N-90's
  `python -B -W error -m unittest discover -s tests && python -B loadtest/search_load.py` runs the
  native `python -m unittest discover -s tests`). Both also need the same baseline and no port
  setting (`free_port_env`: notes_service's smoke test isn't shared). Any other shell syntax (`;`,
  `|`, `||`, redirections, variables, globs, `cd`, VAR=value) isn't read as a chain. The first
  command runs whole in every reading of the chain, so a test it would fail fails in the run too
  (a later command runs only when the ones before it pass: one failing flakily in one reading
  would change that reading's names and cost its catch, so a later command isn't shared), so
  `checks_caught` (any command's catch) and every
  metric keep their definitions; the shared command's own entry may show a catch made by a later
  command of the chain (the load test). Each command's run already stops at its first reading
  when that finds nothing new: the second reading and the fresh-copy recheck run only for what
  failed (likewise for the hidden tests and oughts, Scoring 3). Part `checks` shares the same
  way (`Scorer.shared_checks`): a command that is the same after normalization as one run before
  it gets that run's result, and the first command of a chain that passed passes; either is
  marked
  `same_run_as` in `checks.commands` and isn't run on the final project (bookshop-N-90's native
  tests, about 85 s); only a usable result is shared (one that failed without naming a test or
  hung runs the other command itself). N's
  `caught`, `catch_rate` and the oughta-only rates are not applicable. `--redo catches` adds this
  to a scored trial without planting again, so the pilot's A-E trials keep their bugs, rates and
  scoring cost. The planter sees the same for every variant: not the checks the builder wrote
  (A-E's `oughts/` and `.oughta/`; N's test files, in a tests/test/testing/checks folder or named
  like a test, that are new or changed since the fixture), and the fixture's own tests, which both
  keep (A-E's builder may also write tests outside its rigs, which its planter then sees).
- **Rework** (part `rework`, every variant): the project's files at the trial's start and at each
  request's end (history.git) are compared request by request with difflib; each line is tagged
  with the request that wrote it (the fixture's with 0), and a request that changes or removes a
  line an earlier request wrote reworks it. Only lines with a letter or digit count (not blank
  ones, nor a lone `)` or `"""`), and a line of two words or more removed and written again
  unchanged (trimmed) within one request, in the same kind of file, moved: it keeps its origin.
  Files count as subject (code, docs, data, config) or checks (test files, `oughts/`, `.oughta/`
  rigs, CI workflows, git hooks); the lock file, rig state, B's audit logs, C's stop-hook counter,
  `.claude/`, binaries and by-products (ignored files, not_subject) not at all. `rework_rate` =
  reworked subject lines / subject lines written, `rework_lines` their count: oughta's spec and
  rigs, which N has no counterpart of and which are rarely rewritten, would lower a rate over all
  files. `rework.checks` and `rework.all` (`rework_rate_checks`, `rework_rate_all`) give the rest. A
  request that legitimately changes an earlier decision (pricing r3, bookshop r7, homelab r9)
  reworks lines in every variant alike, so compare it within a task (paired), not as an absolute.
  Trials run before the snapshots existed have none.
- **Time, tokens, cost:** as Scoring 6 (the checks question is scoring cost, not trial cost).
- **Not applicable to N** (`metrics.not_applicable`, None, never 0, and "n/a" in report.py):
  final green (oughta's), the oughta-only catch rates, documented ways (the rubric is oughta's
  docs; no judge runs), spec first, drill/red before lock, relay and the step composites.
- **Contamination check:** N's `final.abs_path_refs` looks at all its files (its checks can be
  anywhere: tests, scripts, CI) for its own project path or other bench files, as A-E's looks at
  their spec and rigs; report.py lists such trials for a look.

report.py's "With vs without oughta" section pairs each oughta variant's trial with N's of the
same task and repetition and gives, per metric above, both means, the mean paired difference
(with − without) and its bootstrap 95% interval, over all tasks and split into new projects
(tasks marked `"greenfield": true` in expectations.json) and existing ones, each split with its
own interval and the number of tasks it rests on. Three tasks are greenfield (ledger_cli, linkcheck, kvstore); a split resting on one task is marked as
not a general claim, and a README claim about new projects needs two or three greenfield tasks.
