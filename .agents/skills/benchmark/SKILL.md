---
name: benchmark
description: Measure whether a change to oughta (its docs, output or workflow) makes agents keep requirements, follow the documented ways, keep steps and catch bugs better, by running isolated agents on fixed tasks under each version and scoring them the same way. Use only when the user asks to benchmark or compare versions of oughta.
---

# Benchmark

Isolated builder agents get the same owner requests on fixed tasks under each version of `oughta`; the harness scores every run the same way (hidden tests, planted bugs and mutants, a blind judge for the documented ways, the steps the agent kept, cost and time) and compares versions in pairs. `DESIGN.md` is the method in full, `RESULTS.md` the December 2026 run behind the README's Benchmarks section and `oughta help design/docs-not-workflow`.

It runs on Windows with Git Bash, Python 3.12+, Rust and Claude Code (`claude` on PATH). Code lives here; data (binaries, runs, scratch, locks) goes to `OBENCH_DIR`, else `obench` in the temp directory, and never into git. Runs take many gigabytes: check free disk first.

## Before starting

Ask, all in one question, for what's missing:
- **The question:** which change is tested, against what.
- **Versions:** each is a git ref of this repository. One of them is always `oughta` as it's used today: main, with one audit after the last request (variant `G`), so the answer says whether the change beats what's in use (`AGENTS.md`).
- **Size:** tasks, model (default sonnet) and repetitions (default 4, condition fresh: reps `f0`-`f3`).
- **Usage cap:** the 5-hour and 7-day start thresholds (`OBENCH_START_5H`, default 75; `OBENCH_START_7D`, default 88).

## Steps

1. **Build each version.** In a worktree of its ref beside this one, apply `patches/bench-log.patch` (every invocation logged to `OUGHTA_BENCH_LOG`, which the scorer reads), `cargo build --release`, and copy the binary to `OBENCH_DIR/bin/oughta-<LETTER>.exe`. Build `oughta-cases.exe` once from main with `patches/drill-cases.patch` (drill case kinds for the scorer) and `oughta-main.exe` from main. A version that differs only in process (audits, reviews, a driver) reuses a binary: `BINARY_FOR` in `harness/run_trial.py` maps each variant to one; add a new letter there and in `VARIANTS` in `harness/report.py`.
2. **Check the tasks.** `python tasks/verify_tasks.py` checks every task's references against its hidden tests, plants and mutants. A new task follows `tasks/README.md`.
3. **Pilot.** One task, one rep, every version; read the transcripts and scores before the full run.
4. **Run.** Write the trials to a file, one `TASK:VARIANT:MODEL:REP` per line, then `python harness/run_batch.py --file FILE --concurrency 3 --start-until 100` in the background with a 2-hour timeout; it scores each trial as it finishes and stops starting new ones at the usage thresholds or when the `HOLD` file exists in the data folder. Run it again for what's left. Keep `bash ~/.claude/usage-guard.sh` running alongside.
5. **Report.** `python harness/report.py --reps 'f[0-3]' --baseline G` prints every metric per version and paired differences with 95% intervals. `harness/targeted_split.py`, `missed_ways.py` and `doc_reads.py` show which documented ways were missed and whether the docs were read.
6. **Record.** Update `RESULTS.md` with the setup, the main table and the paired differences; record the decision as an ought, with a design note when it shapes `oughta`; state the limits with the numbers (one model, few small tasks, in-sample fixes).
7. **Clean up.** `python harness/sweep.py` stops leftover processes; delete the run folders once the report is recorded.

## Rules

- Score every version with the same scorer and judge; never change the rubric for one version. An item found unfair is left out for all, and said so.
- A fix derived from misses on these tasks gains in-sample: test it on a task it wasn't derived from before claiming it.
- Builders are isolated (no instructions, memory or skills from this machine) and edit only their run folder. `harness/edit_hook.py` denies killing processes by name or outside the builder's session; `python harness/test_kill_guard.py` checks it after editing it.
- A trial past `OBENCH_COST_CAP` dollars (default 50) stops and is listed as capped, not scored.
- Background commands stop after 2 hours: run batches with `--start-until` and start them again.
