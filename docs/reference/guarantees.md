# Guarantees

What `oughta` promises so that its answers can be trusted, and how each promise is kept. Each guarantee is an ought in `oughta`'s own spec (`oughts/tool/project/guarantees.yaml`), named after its ID and shown by a native test with the same prefix (`g01_…`). The mechanisms below are how the current version keeps them. IDs are never reused: G13 and G23 are retired.

## Verdicts

| ID | Ought | How it's kept |
|---|---|---|
| G1 | `g01_failure_stays_visible` | A cue-skipped ought reports its last verdict with its age (`✗ FAIL     NAME  last reading 2h ago · cue skipped`). Last verdicts count toward the exit code exactly like fresh ones, but only while they were read under the hashes computed now. A skipped ought with no such verdict counts as not passing. Cues get `ctx.previous_reading`, and must fire on any relevant change while the last verdict isn't `PASS` (`oughta help rig`): a cue that only fires on new problems would never re-read after a fix. `oughta run NAME --skip-cue` always re-reads. |
| G2 | `g02_verdicts_come_from_completed_readings` | Timed-out or crashed probes give `ERROR`, never `PASS`; interrupted runs write nothing (G8). A verdict is only ever a `Verdict` value returned by the probe; `ERROR` can't be returned, only caused. |
| G3 | `g03_order_independent_context` | `ctx.current_time` is taken once at the start of the run, and the targets of `create_context_for_rig` are seen as of then: their state is read when the run starts, and their drift, which only the boundary decides (G5), is worked out the first time a rig names them, without counting toward that rig's time. An ought's own previous reading is read while the run holds that ought's `state/.guard`. A shared fixture's value is made on its own, with a context that has the run's time and no ought name, store, previous reading or environment variables, so it's the same whichever probe asks first. Rigs that share a subject coordinate themselves. |
| G22 | `g22_abstract_never_looks_better` | An abstract ought's derived verdict is the worst of its concrete descendants that aren't WIP, plus WIP ones still in the lock. A drifted, never-read or still-locked WIP descendant counts as `UNKNOWN`, so only an all-`OK`, all-`PASS` subtree shows `PASS`. With none, it shows `WIP`. Derived verdicts never count toward the exit code. |
| G24 | `g24_misuse_never_breaks_the_tool` | Every way of skipping, bypassing or hand-editing ends as visible drift, a failing verdict or a parse error, never a crash, a silent pass or corrupted state. Enforced rules have no override flags. Bad format is a parse error naming file and line (exit 2), and nothing half-runs. Abandoned or freshly cloned projects only lack previous verdicts; a lock from an older `oughta` is refused with the fix, `oughta lock` (G14). The exceptions are `state/` and audit logs, which aren't hashed: hand-editing them is out of scope, and caught by CI (which starts with no state) and audits. |
| G25 | `g25_drill_cases_gate_locking` | `oughta lock` runs the drill cases (5-second limit) before recording new hashes and refuses on any mismatch or error. It never runs the real probe. |

## Cue and store state

| ID | Ought | How it's kept |
|---|---|---|
| G4 | `g04_store_advances_only_when_it_should` | The store is transactional: the cue and probe work on a copy, saved atomically only when the outcome is `PASS`, `FAIL` or `SKIPPED`. It's discarded on `UNKNOWN`, `ERROR`, interruption, for a context made with `create_context_for_rig`, and always for drill probes. A real reading done as a drill fallback keeps it, like any real reading. |

## Execution

| ID | Ought | How it's kept |
|---|---|---|
| G5 | `g05_readings_cant_change_the_boundary` | `run`, `drill` and `lock` hash every file in `oughts/` (ignored ones and ones reached through links too: the spec reads them), the lock, and the hashed files of `.oughta/rigs/`, `.oughta/shared/` and `.oughta/audits/` once before working out drift and once after all cues, probes and drill cases, and after every shared fixture the run started is made or has failed. On any change, every reading of that invocation, including one whose cue said not now, is `ERROR (boundary modified during the run)` and nothing is recorded. `lock` records the hashes taken before its drills and refuses if they changed. Ignored files in `.oughta/`, including `state/`, aren't covered: not touching `state/` is a rule of the rig contract. |
| G6 | `g06_minimal_environment` | Rig functions receive only the environment variables they declare as parameters; commands they run get the minimal environment (`oughta help contract`) plus those variables. `PATH`, `HOME` and the locale can still differ between cron and a shell; rigs that depend on them pin what they need (`oughta help guide/hashing-boundary`). A required variable that isn't set is `ERROR`, never a silent default. |
| G7 | `g07_no_processes_outlive_the_run` | Each process started by `run_command` runs in its own process group (Unix) or Job Object (Windows) from its start: on Windows it starts suspended until it is in the job. On Linux, `oughta` is also a child subreaper and, at the end of the run, kills every remaining descendant, including ones that left their group; it waits for the end of the run because other readings' processes are still running. On Windows the Job Object kills the whole tree. On macOS the process group is killed. A group already empty when its command returns, or once the command is stopped at its timeout, isn't signalled at the end, since its ID may have been reused. |
| G8 | `g08_interrupt_writes_nothing` | On SIGINT or SIGTERM, `oughta` kills every process its rigs and shared fixtures started (their process groups on Unix, their Job Objects on Windows), writes no readings or store changes from this run (readings are only written at the end of a run, after the final boundary hash, and an interrupt up to then writes none), and exits 130. This holds from the start of the command, also while a run waits for an `oughta lock` to finish. |
| G9 | `g09_bounded_resources` | Every cue has a fixed 1-second timeout (a cue over it is run once more, alone, after the rest of the run, and only the second try counts), every probe the `timeout_in_ms` of its `.probe` (default 60000), every drill 5 seconds per ought, every shared fixture the `timeout_in_ms` of its declaration; a probe waiting for a fixture waits within its own limit. A probe's wall-clock time can exceed its `timeout_in_ms` by the time `oughta` takes to load each ought it names with `ctx.create_context_for_rig` (at most 5 seconds each, once per run); its own work still gets exactly its limit. Pure Starlark code is stopped too: the deadline is checked before every statement (work that runs no statement is under Known gaps). `ctx.read_file` reads at most 16 MiB (a bigger file is an `Err`). Each command stream and the `print()` output are capped at 1 MiB, keeping the last 1 MiB after a `[oughta: N earlier bytes dropped]` line. |
| G10 | `g10_no_recursion_or_deadlock` | `run`, `drill`, `lock` and `init` refuse inside a rig of the same project (`OUGHTA_IS_RUNNING`); a load loop makes the ought `BROKEN`. |
| G21 | `g21_identical_rig_language_missing_command_loud` | Rigs run in the embedded Starlark interpreter, identical on every platform, with no external interpreter or shell. A missing command gives a `CommandError` of kind `NotFound` naming it. |

## Hashing and the lock

| ID | Ought | How it's kept |
|---|---|---|
| G11 | `g11_no_back_door_into_the_boundary` | Any symlink in the hashed set, and `load()` of any file outside it (an ignored file, `..`, an absolute path), make the ought `BROKEN`. |
| G12 | `g12_any_change_changes_the_hash` | `rig_hash` covers the paths and contents of the rig, `shared/` and every loaded rig, with line endings normalized to LF, so a CRLF checkout on Windows hashes the same. |
| G14 | `g14_damaged_or_older_lock_refused` | Merge-conflict markers, unknown fields or a malformed hash exit 2 with a fix ("resolve the conflict, then run `oughta lock`"). The lock's single `format_version` covers both the lock format and the rig contract, and is bumped when either changes incompatibly. A lock with a newer `format_version` is refused: install a newer `oughta`. Before 1.0, a lock with an older format version is never read: every command that reads it exits 2 saying to run `oughta lock`, which ignores its entries, locks every ought anew under the current contract and says the lock was from an older `oughta` (`oughta help upgrade`). A native test keeps a sample lock from every released version. |
| G15 | `g15_lock_written_deterministically` | The output is deterministic: oughts sorted by name (so moving an ought in the spec never rewrites the lock), fields in a fixed order, one per line, no timestamps. Two branches that each add an ought sorting next to the same one can still conflict in the lock: resolve the conflict (keep either side), then run `oughta lock` (E0501). |
| G16 | `g16_hashing_identical_everywhere` | Paths are hashed with `/` separators, relative to `.oughta/`, in a fixed group order (`oughta help reference/lock-format`); only the project's own `.gitignore` files decide what's hashed, matching case-sensitively; only files count, not empty directories; line endings are normalized. Golden-hash native tests pin the algorithm on Linux, macOS and Windows. |
| G27 | `g27_links_checked_out_as_files_refused` | With `core.symlinks` off, git checks a symbolic link out as a plain file holding its target. Read that way, a link to a folder of oughts would hold none, and `oughta lock` would remove their rigs. `oughta` recognizes such a file by its name and content (`oughta help E0315`), and every command that loads the project exits 2 with E0315 before changing anything. |

## State and safety

| ID | Ought | How it's kept |
|---|---|---|
| G17 | `g17_concurrent_runs_safe` | Runs and drills hold `.oughta/run.guard` shared, and each ought's `state/.guard` while reading it; state is written atomically and history appends are fsynced. |
| G18 | `g18_corrupt_history_harmless` | Unreadable lines in an ought's `history.jsonl` are skipped with a warning; a damaged `last.json` means no previous verdict. This is the one warning in `oughta`: a crash can leave a partial last line, and history never decides a verdict or an exit code. |
| G19 | `g19_probe_output_not_in_git` | `oughta run` and `oughta drill` refuse to start if the rigs' `state/` folders aren't git-ignored, because probe output can contain secrets. `oughta init` sets this up. |

## Exit code

| ID | Ought | How it's kept |
|---|---|---|
| G20 | `g20_exit_zero_means_verified` | `oughta run` and `oughta drill` exit 0 only if everything that counts is `PASS` or `DRILL PASS` (`oughta help reference/drift-and-verdicts`). Identical locally and in CI; no flag relaxes it. |
| G26 | `g26_crash_reported_as_a_bug` | A panic in `oughta` ends the command with exit 3, which nothing else uses. A panic hook replaces Rust's own report with E0704 on standard error: that this is a bug in `oughta`, how to report it (`oughta help feedback`), and the panic's location and message. With `--format json`, the same error is also on standard output, like every other error except an interrupt (E0703), so a caller parsing it never gets empty output. |

## Known gaps

- **macOS process escape (G7).** On macOS only the process group is killed. A descendant that calls `setsid` leaves the group and can outlive the run. On Linux the subreaper kills it at the end of the run, and on Windows the Job Object kills it with the rest of the tree.
- **Escape from a timed-out command (G7).** On Unix, a process that leaves its command's process group (as `setsid` does) isn't stopped when the command reaches its `run_command` timeout. On Linux it keeps running until the end of the run; on macOS it can outlive the run (above).
- **Processes started by a system service (G7).** A process a system service starts at a command's request (WMI on Windows, Task Scheduler, `systemd-run`, a docker daemon) isn't a descendant of the command, so it can outlive the run on every system.
- **Work between statements (G9).** The deadline is checked before every statement, so work that runs no statement isn't stopped at the deadline. 5 seconds after it, `oughta` stops the whole command with E0421 (every process rigs started is killed, nothing is written), so the machine never runs out of memory, but the other oughts of that run get no reading. This happens with typechecking whose types grow without end, and with a single built-in call that runs long, such as `sorted(list(range(N)))` with a huge `N`, a comprehension over a huge range, or a `for` loop whose body is only `pass`. Starlark also runs built-in calls with constant arguments while compiling a `def`, so a rig can take that long to load. Keep large work in commands run through `ctx.run_command`.
