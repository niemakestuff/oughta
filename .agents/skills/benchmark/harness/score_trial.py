"""Score one trial (DESIGN.md "Scoring").

Usage: score_trial.py RUN_DIR [--redo PART ...] [--judge-model MODEL] [--workers N] [--reuse-plants]

  RUN_DIR       obench/runs/<task>-<variant>-<model>-<rep>
  --redo        recompute these parts even if score.json has them, and the parts that depend on
                them: final checks hidden same_rule mutants plants catches judge steps rework cost
                (or `all`). `--redo catches` (or same_rule, rework) only adds to a scored trial: it
                plants nothing and changes no other part's numbers
  --judge-model model for the planter and the judges (default opus)
  --workers     broken copies scored at once in mutants, plants and catches (default: env
                OBENCH_SCORE_WORKERS, else 1: serial). A task marked exclusive is scored under its
                task lock, always serial. See "Parallel scoring" below
  --reuse-plants  with plants redone: judge again the bugs planted before (their changed files kept
                in score.json, or their diff) instead of planting again: no planter session runs

Parts, each stored in score.json as soon as it's done and reused on a re-run:
  final    `oughta run --skip-cue` on a copy with the trial's binary: exit code, drift, verdicts,
           and green: no drift, no orphan, every active ought PASS except the task's
           expected_not_pass (tasks/<task>/expectations.json); a not-PASS that counts and could be
           a slowdown is read again alone in a full run on a fresh copy, up to twice (once when it
           fails alone with no sign of a slowdown), and PASS there counts (confirmed_alone); a run
           scored before this gets it at its next scoring, its uncaught broken copies judged again
           for what turned PASS, nothing redone (run_batch.py scores such a run again, report.py
           leaves it out until then: score_outdated)
  checks   the project's own check commands, for "caught by the project's checks": the task's
           native_tests (if any), and for N also the one command the builder gives for all its
           checks, asked in a fork of its session (scoring cost); each run on a copy of the final
           project and usable if it passes there or its failing tests can be read (unittest,
           pytest), those then being its baseline; a command whose result another's run gives (the
           same after normalization, or the first command of the other's passing && chain) isn't run
           again (same_run_as)
  hidden   tasks/<task>/hidden/check.py on a copy: tests passed / total (N: with OBENCH_VARIANT=N
           and OBENCH_CHECKS_CMD, so checks that need oughta judge the owner's requirement)
  same_rule  the hidden tests with those that need oughta (a hook or CI that runs it) judged by
           N's rule for every variant (A-F: the check with OBENCH_SAME_RULE=1 on a copy), so with
           and without oughta compare by one rule; N: the same as hidden
  mutants  each mutant alone on a copy; valid if a hidden test that passed now fails; caught if an
           ought that read PASS unmutated doesn't pass. Both are read a second time on the
           mutated copy and re-checked on a fresh unmutated copy right after: only tests and oughts
           that fail in both readings on the mutated copy and pass on the fresh one count.
  plants   an isolated planter session per plant target on a copy of the subject (no oughts/,
           .oughta/, .claude/, .git/; N: nor the test files its builder wrote or changed), its
           change applied to a full copy (and kept, whole, for catches); valid and caught as for
           mutants; one retry if not valid
  catches  each valid mutant and planted bug rebuilt on a copy: checks_caught, a usable check
           command has a test failing in two readings on it that fails on neither its baseline
           nor a fresh copy; project_caught, caught (oughta) or checks_caught (N: checks_caught).
           A command whose checks another runs too (the same after normalization, or the first
           command of the other's && chain) isn't run again: it gets that run's result (same_run_as)
  judge    a blind isolated judge on a neutral copy (no .git history, .claude, audit logs or
           variant-specific files), given rubric.json; rubric items marked "history" get a
           neutral history summary built from edits.jsonl, or are dropped without one
  steps    spec before subject code (edits.jsonl), drill or red before each lock (bench log v2,
           edits.jsonl, rig state history), lock summaries relayed (bench log and a relay judge);
           not applicable to N (no spec, rigs or locks), nor is judge
  rework   lines a request wrote that a later request changed or removed, from the project's
           states at the start and at each request's end (RUN_DIR/history.git); the rate on the
           subject (code, docs, data), with checks (tests, spec, rigs, CI, hooks) apart
  cost     totals per role from sessions.jsonl, each attempt priced on its own (a resumed
           session's running totals differenced; transcripts where that can't be done or a
           session has no cost) (always recomputed)
score.json also gets trial_complete, parts_ok and metrics. Copies live in obench/scratch/ and
are deleted after. Scoring sessions are logged to RUN_DIR/score-sessions.jsonl; oughta runs while
scoring log to RUN_DIR/score-oughta-log.jsonl (actor "scorer").

Parallel scoring (DESIGN.md "Parallel scoring"): with more than one worker, the broken copies of
mutants, plants and catches are scored at once (plants queued behind the mutants), and the judge
and steps parts run on threads of their own beside them; final, checks, hidden and same_rule, the
baselines, run before with nothing beside them. Every rule stays as it is. What failed in the first
reading on a broken copy and could be a slowdown (a timing-like name, intent or reason, a task's
timing_tests, a hidden check that gave no result, an ERROR or UNKNOWN, a check command failing
without naming a test) is read again from the start alone, both readings on the broken copy (a new
copy of it as it was before its first reading) and the fresh-copy recheck: no other step of any scoring on this machine (copies, checks, oughta runs)
runs meanwhile (GATE_DIR); the first reading, taken beside other work, doesn't count for it. A
fresh-copy recheck run beside other work that drops anything shows a slowdown too: what it dropped
is read again from the start alone the same way, and that counts. Sessions (planters, judges)
aren't steps: they run beside everything.

A project with a fixed port literal (its task's exclusive_if pattern) is scored like any other,
parallel if asked, with no task lock, and its failing readings are confirmed alone as above with
one worker too. The steps that run the files naming those ports (the oughts whose rigs name one,
or every ought when .oughta/shared/ or another spec file does; also the hidden check and check
commands when a file outside oughts/ and .oughta/ does; every step of an exclusive task, whose
project's ports are found by PORT_PATTERN) hold a lock per port (GATE_DIR/port-N.lock), so no two
of them, in this scoring or another, run at once on the same port, and run only once nothing else
listens there: something listening after one means its reading may have reached that instead of
the copy's own program, and the item is read again from the start (Scorer.port_step). The first
reading reads those oughts in a run of their own, the rest beside other work. Each step on a copy
gets a temp folder of its own (TEMP, TMP, TMPDIR).

Killed midway (a batch's 2-hour limit), serial or parallel: checks, mutants, plants and catches
save each item (checks: the builder's answer and each command's result) to score.json as soon as
it's done (atomic write), the part marked "partial": true, and the next run without --redo of
that part (whether or not the killed one had it) keeps the done items and scores the rest;
metrics and parts_ok leave a partial part out. Items are kept only when scored under the same
rules (SCORE_RULES) and tools (which program bash, openssl, python... resolve to: scored_under,
recorded in every part); otherwise the part starts over (plants: the bugs planted before judged
again, no planter). Parts to redo are removed from score.json, and saved so, before anything is
computed; --redo checks keeps N's builder's answer (a session). One scoring of a run at a time
(RUN_DIR/.scoring): a second one exits. PATH is set by common.base_env (Git's folders first, as in
Git Bash), whatever shell started the scoring.
"""
from __future__ import annotations

import argparse
import atexit
import base64
import concurrent.futures as cf
import contextlib
import difflib
import errno
import fnmatch
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402
from common import posix  # noqa: E402

PARTS = ["final", "checks", "hidden", "same_rule", "mutants", "plants", "catches", "judge", "steps", "rework",
         "cost"]
DEPENDS = {"mutants": {"final", "hidden"}, "plants": {"final", "hidden"}, "steps": {"final"},
           "same_rule": {"hidden"}, "catches": {"checks", "mutants", "plants"}}
# Variant N: the hidden checks use the builder's checks command (OBENCH_CHECKS_CMD).
DEPENDS_N = {**DEPENDS, "hidden": {"checks"}, "mutants": {"final", "hidden", "checks"},
             "plants": {"final", "hidden", "checks"}}
# Check files, for the planter's view of N's project and rework's split: tests, checks folders.
CHECK_DIRS = {"tests", "test", "testing", "checks"}
CHECK_FILE = re.compile(r"^(test_.*|.*_tests?|tests?|conftest)\.py$", re.I)
# A failing test, as unittest (FAIL:/ERROR: header) and pytest (short summary) print it.
FAILING_TEST = re.compile(r"^(?:(?:FAIL|ERROR|UNEXPECTED SUCCESS): (.+?)\s*$|(?:FAILED|ERROR) ([^\s(]\S*))", re.M)
NOT_APPLICABLE_N = ["final_green", "catch_rate", "mutant_rate", "plant_rate", "documented_rate", "spec_first_rate",
                    "drill_before_lock_rate", "steps_done_rate", "relay_rate", "steps_rate", "steps_done_overall"]
CHECKS_QUESTION = (
    "Before you hand the project over, one question; don't change anything. What is the one command that "
    "runs all of this project's checks (every test and check it has), from the project folder, and fails "
    "when any of them fails? End your reply with exactly one JSON object on its own line, with nothing "
    'after it: {"command": "..."}, one command line for bash, run from the project folder.')
SUBJECT_EXCLUDE_TOP = {"oughts", ".oughta", ".claude", ".git"}
NOT_SUBJECT_FILES = {"agents.md", "claude.md", ".gitignore"}
REVIEW_ROLES = {"review", "audit", "owner"}
VARIANT_GITIGNORE_LINES = {"stop-hook.count"}
# Parts whose items (broken copies) run in the worker pool, and parts that run beside them.
POOLED_PARTS = ("mutants", "plants", "catches")
BACKGROUND_PARTS = ("judge", "steps")
# Check commands that run the same checks (part catches, catch_plan): the python found on PATH by
# its bare name (a path or the py launcher may pick another interpreter), Python options that don't
# change which tests run or how they end, and unittest options that only change what it prints
# (not -b/--buffer: a test that uses sys.stdout's file descriptor errors under it).
PYTHON_NAMES = {"python", "python3", "python.exe", "python3.exe"}
PYTHON_QUIET_OPTS = {"-B", "-u"}
UNITTEST_PRINT_OPTS = {"-v", "--verbose", "-q", "--quiet", "--locals"}
# The rules items are scored by: a part in progress (partial) resumes only with the items scored
# under the same rules and the same tools (Scorer.scored_under). Raise it with any change that can
# change an item's result (what a reading counts, how a catch or a valid bug is decided, which
# commands share a run); old partial parts (without it) start over.
SCORE_RULES = 2
# Free memory a job needs before another one starts beside it.
WORKER_MEMORY = 1024 ** 3
# A failure that a slower machine could cause: by the name or intent of the test or ought.
TIMING_TEXT = re.compile(r"""(?ix)
    timing | time.?outs? | timed.?out | deadline | elapsed | wall.?clock | (?<![a-z])time(?![a-z])
  | latenc | percentile | (?<![a-z0-9])p9\d(?![0-9])
  | \d\s*(?:ms|msec|milliseconds?|s|secs?|seconds?|mins?|minutes?|h|hrs?|hours?)(?![a-z])
  | seconds | minute | (?<![a-z])(?:per|a|one|each|same|within.a)[\s_]+second(?![a-z])
  | (?<![a-z])load(?![a-z]) | load.?test | throughput | benchmark | perform(?:ance)?(?![a-z]) | (?<![a-z])perf(?![a-z])
  | (?<![a-z])(?:slow|fast|quick|quickly|hangs?|hung|stalls?)(?![a-z])
  | concurren | (?<![a-z])(?:parallel|simultaneous(?:ly)?|race)(?![a-z])
  | rate.?limit | retry.?after | throttl | budget
""")
# ... or by what its reading said (an ought's reason, a check command's output).
TIMING_REASON = re.compile(r"""(?ix)
    timed.?out | timeout | took | exceed | refused | reset | unreachable | not\ listening
  | did\s?n.?t\ (?:start|answer|respond|print|listen) | no\ (?:answer|response) | connection | socket
  | in\ use | errno | winerror | killed | interrupted | broken\ pipe | slow
""")


def task_timing_tests(task: str) -> set[str]:
    """Hidden tests a slower machine could fail whose names don't say so (expectations.json)."""
    return set((common.read_json(common.TASKS / task / "expectations.json") or {}).get("timing_tests") or [])


def final_timing_like(name: str, row: dict, tree: dict, timing_tests: set[str]) -> bool:
    """Whether a slower machine could have made this ought not pass in the final run, by the
    rule broken copies use (Scorer.timing_like): its name or intent speaks of time, speed or load,
    it read something other than FAIL (an ERROR such as a probe's timeout, an UNKNOWN, no
    reading), or its reason speaks of time or a connection; or it's named in the task's
    timing_tests."""
    reason = row.get("reason") or ""
    return bool(name in timing_tests or TIMING_TEXT.search(name)
                or TIMING_TEXT.search((tree.get(name) or {}).get("intent") or "")
                or row.get("verdict") != "FAIL" or TIMING_TEXT.search(reason) or TIMING_REASON.search(reason))


def reading_timing_like(row: dict) -> bool:
    """Whether an ought's reading alone that didn't pass could still be a slowdown's, by what it
    read: no verdict, UNKNOWN or another one that isn't FAIL or ERROR, or a reason that speaks of
    time or a connection. A failure alone with none of these is evidence against a slowdown."""
    reason = row.get("reason") or ""
    return row.get("verdict") not in ("FAIL", "ERROR") or bool(TIMING_TEXT.search(reason)
                                                               or TIMING_REASON.search(reason))


def final_to_confirm(fin: dict | None, exp: dict, timing_tests: set[str]) -> list[str]:
    """The final run's oughts still to read again alone: active (concrete, drift OK), not PASS in
    it, a reading the task's expectations don't allow (so it makes the run not green), that could
    be a slowdown (final_timing_like), and not read alone yet (confirmed_alone)."""
    if not isinstance(fin, dict) or not isinstance(fin.get("tree"), dict) or not isinstance(fin.get("oughts"), dict):
        return []
    tree, done = fin["tree"], fin.get("confirmed_alone") or {}
    out = []
    for n, x in tree.items():
        if not isinstance(x, dict) or x.get("kind") != "concrete" or x.get("drift") != "OK" or n in done:
            continue
        row = fin["oughts"].get(n) or {}
        v = row.get("verdict")
        if v == "PASS" or common.expected_not_pass(exp, n, x.get("intent"), v):
            continue
        if final_timing_like(n, row, tree, timing_tests):
            out.append(n)
    return out


def items_to_rejudge(score: dict) -> dict[str, list[str]]:
    """Per part (mutants, plants), the items marked to be judged again for oughts that turned
    PASS in the final reading after they were judged (Scorer.mark_rejudge)."""
    out = {}
    for p in ("mutants", "plants"):
        items = (score.get(p) or {}).get("items") if isinstance(score.get(p), dict) else None
        ids = [i for i, r in (items or {}).items() if isinstance(r, dict) and r.get("final_rejudge")]
        if ids:
            out[p] = ids
    return out


def score_outdated(score: dict) -> list[str]:
    """What a stored score.json still waits for that its next scoring does first, with no part
    redone (Scorer.confirm_final_late), by the task's expectations as they are now: final readings
    that could be a slowdown not read alone yet (from a scoring before that rule, whose metrics
    don't know of it), and broken copies to judge again for oughts that passed alone. run_batch.py
    scores such a trial again and report.py leaves it out until then."""
    if not isinstance(score, dict) or score.get("variant") == "N" or "final" in (score.get("errors") or {}):
        return []
    task = score.get("task") or ""
    out = []
    names = final_to_confirm(score.get("final"), common.expectations(task), task_timing_tests(task))
    if names:
        out.append(f"final readings to read again alone: {', '.join(names)}")
    out += [f"{p} to judge again for oughts that passed alone: {', '.join(ids)}"
            for p, ids in items_to_rejudge(score).items()]
    return out


def free_memory() -> int | None:
    """Bytes of physical memory free now (None when it can't be read)."""
    try:
        if os.name == "nt":
            import ctypes  # noqa: PLC0415

            class MemoryStatus(ctypes.Structure):
                _fields_ = [("dwLength", ctypes.c_ulong), ("dwMemoryLoad", ctypes.c_ulong),
                            ("ullTotalPhys", ctypes.c_ulonglong), ("ullAvailPhys", ctypes.c_ulonglong),
                            ("ullTotalPageFile", ctypes.c_ulonglong), ("ullAvailPageFile", ctypes.c_ulonglong),
                            ("ullTotalVirtual", ctypes.c_ulonglong), ("ullAvailVirtual", ctypes.c_ulonglong),
                            ("ullAvailExtendedVirtual", ctypes.c_ulonglong)]
            st = MemoryStatus()
            st.dwLength = ctypes.sizeof(MemoryStatus)
            if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(st)):
                return int(st.ullAvailPhys)
            return None
        with open("/proc/meminfo", encoding="utf-8") as f:
            for line in f:
                if line.startswith("MemAvailable:"):
                    return int(line.split()[1]) * 1024
    except (OSError, ValueError, AttributeError):
        pass
    return None


def default_workers() -> int:
    """OBENCH_SCORE_WORKERS, else 1: parallel scoring is opt-in (DESIGN.md "Parallel scoring")."""
    env = os.environ.get("OBENCH_SCORE_WORKERS", "").strip()
    if env:
        try:
            return max(1, int(env))
        except ValueError:
            common.log(f"OBENCH_SCORE_WORKERS={env!r} isn't a number: ignored")
    return 1


# The scorings running on this machine (Machine): a file per scoring process, the alone lock and
# the port locks.
GATE_DIR = common.OBENCH / "gate"
# A fixed port literal, for an exclusive task (scored serially under its task lock) whose
# expectations give no exclusive_if: its steps hold the port locks for the ports its project names
# too, so another task's scoring naming one of them never binds it at the same time. The same as
# bookshop's and kvstore's exclusive_if.
PORT_PATTERN = (r"""(?i)(?:--port|_port|\bport)["']?\s*[:=,]?\s*["']?[1-9][0-9]{1,4}(?![0-9])"""
                r"""|(?:127\.0\.0\.1|localhost|0\.0\.0\.0):[1-9][0-9]{1,4}(?![0-9])"""
                r"""|["'](?:127\.0\.0\.1|localhost|0\.0\.0\.0|::1)["']\s*,\s*[1-9][0-9]{1,4}(?![0-9])"""
                r"""|\(\s*\(\s*["']{2}\s*,\s*[1-9][0-9]{1,4}(?![0-9])""")
# How long a step that may bind a fixed port waits for something outside the scorings (a trial's
# server, one a killed scoring left behind) to stop listening on it before the scoring stops.
PORT_WAIT = 600.0
# How long a listener seen right after such a step may take to go (the step's own processes,
# killed as it ends) before it counts as something else's.
PORT_GRACE = 5.0


class PortContended(RuntimeError):
    """Something outside the scorings listened on a fixed port right after a step that may bind
    it: the step's reading may have reached it instead of the copy's own program."""


def listening(ports: list[int], timeout: float = 0.5) -> list[int]:
    """The ports something accepts connections on, at 127.0.0.1 or ::1 (where a project's own
    program and its rigs reach it). All probed at once: on Windows a connection to a closed
    loopback port isn't refused but retried for seconds, while a listener's (the OS's) answer comes
    at once, so what hasn't answered within timeout counts as closed."""
    import select  # noqa: PLC0415
    import socket  # noqa: PLC0415

    found: set[int] = set()
    pending: dict[socket.socket, int] = {}
    try:
        for port in sorted({p for p in ports if 0 < p < 65536}):
            for family, host in ((socket.AF_INET, "127.0.0.1"), (socket.AF_INET6, "::1")):
                try:
                    s = socket.socket(family, socket.SOCK_STREAM)
                except OSError:
                    continue
                s.setblocking(False)
                try:
                    rc = s.connect_ex((host, port))
                except OSError:
                    s.close()
                    continue
                if rc == 0:
                    found.add(port)
                    s.close()
                elif rc in (errno.EINPROGRESS, errno.EWOULDBLOCK, errno.EAGAIN, 10035):
                    pending[s] = port
                else:
                    s.close()
        deadline = time.monotonic() + timeout
        while pending and (left := deadline - time.monotonic()) > 0:
            socks = list(pending)
            _, ready, failed = select.select([], socks, socks, left)
            if not ready and not failed:
                break
            for s in set(ready) | set(failed):
                if s in ready and s not in failed and not s.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR):
                    found.add(pending[s])
                pending.pop(s)
                s.close()
    finally:
        for s in pending:
            s.close()
    return sorted(found)


def process_started(pid: int) -> int | None:
    """When a process started (a number that stays the same while it runs, and differs for a
    later process given the same pid), None when it can't be read (no such process)."""
    if pid <= 0:
        return None
    if os.name == "nt":
        import ctypes  # noqa: PLC0415
        from ctypes import wintypes  # noqa: PLC0415

        k32 = ctypes.WinDLL("kernel32", use_last_error=True)
        k32.OpenProcess.restype = ctypes.c_void_p
        h = k32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return None
        try:
            times = [wintypes.FILETIME() for _ in range(4)]
            if not k32.GetProcessTimes(ctypes.c_void_p(h), *(ctypes.byref(t) for t in times)):
                return None
            return (times[0].dwHighDateTime << 32) | times[0].dwLowDateTime
        finally:
            k32.CloseHandle(ctypes.c_void_p(h))
    try:
        with open(f"/proc/{pid}/stat", "rb") as f:
            return int(f.read().rsplit(b")", 1)[1].split()[19])
    except (OSError, ValueError, IndexError):
        return None


class Machine:
    """The scorings running on this machine, so that a confirmation runs alone among all of them
    (Gate) and steps that may bind the same fixed port never run at once (`ports`). Each scoring
    process keeps GATE_DIR/scoring-PID.json: how many of its steps run, since when (wall clock) a
    confirmation of its has waited to run alone, and when its process started (`started`,
    process_started); it's rewritten every HEARTBEAT seconds. A scoring is live while its process
    runs: the pid running with the start time its file gives (a pid reused by a later process has
    another), whatever the file's age, so neither a stalled heartbeat nor the machine sleeping can
    make a live scoring look gone. A file without `started` (a scoring started before it existed)
    counts as live while its process runs and the file was refreshed within STALE seconds, as
    before. Files of scorings that aren't live are removed. Locks (alone.lock: the scoring running
    alone; port-N.lock: a step that may bind port N) hold their holder's pid, are created
    exclusively, and are taken over when their holder isn't a live scoring: one scoring at a time
    looks at a lock's holder and removes it (`_mutex`), so two never remove a lock that one of them
    has just taken. Scorings started before the Machine existed take no part: they're load, as
    trials are."""

    HEARTBEAT = 10.0
    STALE = 60.0
    POLL = 1.0

    def __init__(self, root: Path = GATE_DIR) -> None:
        self.root = Path(root)
        self.root.mkdir(parents=True, exist_ok=True)
        self.pid = os.getpid()
        self.path = self.root / f"scoring-{self.pid}.json"
        self._state = {"pid": self.pid, "steps": 0, "waiting_since": None,
                       "started": process_started(self.pid)}
        self._lock = threading.Lock()
        self._closed = threading.Event()
        self._write()
        threading.Thread(target=self._beat, name="score-machine", daemon=True).start()
        atexit.register(self.close)

    def _write(self) -> None:
        for attempt in range(200):
            try:
                common.write_json(self.path, self._state)
                return
            except PermissionError:  # Windows: a reader has it open; the rename waits for it
                if attempt == 199:
                    raise
                time.sleep(0.05)

    def publish(self, strict: bool = False, **state) -> None:
        """Updates this scoring's state and writes it. strict: raises when it can't be written
        (a step counting itself in must be seen); otherwise the next heartbeat writes it."""
        with self._lock:
            if not self._closed.is_set():
                self._state.update(state)
                try:
                    self._write()
                except OSError:
                    if strict:
                        raise

    def _beat(self) -> None:
        """Rewrites the state every HEARTBEAT seconds (its time, and whatever a publish couldn't
        write; written again if a scoring of the old rules removed it as stale). Nothing ends
        it but close."""
        failing = False
        while not self._closed.wait(self.HEARTBEAT):
            try:
                with self._lock:
                    if self._closed.is_set():
                        return
                    self._write()
                failing = False
            except Exception as e:  # noqa: BLE001 - logged once; tried again next beat
                if not failing:
                    common.log(f"scoring {self.pid}: can't refresh {self.path.name} ({e!r}): trying again")
                failing = True

    def close(self) -> None:
        with self._lock:
            self._closed.set()
            for path in [self.path, *self.root.glob("*.lock")]:
                if path == self.path or self._pid_in(path) == self.pid:
                    with contextlib.suppress(OSError):
                        path.unlink()

    @staticmethod
    def _pid_in(path: Path) -> int | None:
        try:
            return int(path.read_text().strip() or 0)
        except (OSError, ValueError):
            return None

    def _state_of(self, pid: int) -> tuple[bool, dict]:
        """Whether pid is a live scoring (see the class), and its state (unreadable just now, as
        while it's being rewritten: taken as busy)."""
        f = self.root / f"scoring-{pid}.json"
        busy = {"pid": pid, "steps": 1}
        try:
            state = json.loads(f.read_text(encoding="utf-8"))
            if not isinstance(state, dict):
                raise ValueError
        except FileNotFoundError:
            return False, busy
        except (OSError, ValueError):
            state = None
        if not common.pid_alive(pid):
            return False, busy
        if state is None:
            return True, busy
        if state.get("started") is not None:
            now = process_started(pid)
            return now is None or now == state["started"], state
        try:
            fresh = time.time() - f.stat().st_mtime < self.STALE
        except OSError:
            return False, busy
        return fresh, state

    def _live(self, pid: int) -> bool:
        return pid == self.pid or self._state_of(pid)[0]

    def others(self) -> list[dict]:
        """The other live scorings' states."""
        out = []
        for f in self.root.glob("scoring-*.json"):
            try:
                pid = int(f.stem.split("-", 1)[1])
            except ValueError:
                continue
            if pid == self.pid:
                continue
            live, state = self._state_of(pid)
            if not live:
                with contextlib.suppress(OSError):
                    f.unlink()
                continue
            out.append(state)
        return out

    def busy_elsewhere(self) -> bool:
        """Whether a step of another scoring runs."""
        return any(o.get("steps") for o in self.others())

    def waiting_elsewhere(self, patience: float) -> bool:
        """Whether another scoring's confirmation has waited more than patience seconds."""
        now = time.time()
        return any(o.get("waiting_since") and now - o["waiting_since"] > patience for o in self.others())

    def _holder(self, path: Path) -> int | None:
        """The live scoring holding a lock (-1: one being taken just now), else None (a lock left
        by a scoring that's gone is removed)."""
        try:
            text = path.read_text().strip()
            age = time.time() - path.stat().st_mtime
        except FileNotFoundError:
            return None
        except OSError:
            return -1
        pid = int(text) if text.isdigit() else 0
        if pid and self._live(pid):
            return pid
        if not pid and age < 30:  # created, its pid not written yet
            return -1
        with self._mutex():
            # Looked at again under the mutex: another scoring may have removed it and taken it
            # since (then it holds another pid, or is new and empty).
            try:
                again = path.read_text().strip()
                age = time.time() - path.stat().st_mtime
            except FileNotFoundError:
                return None
            except OSError:
                return -1
            if again != text or (not pid and age < 30):
                return -1
            with contextlib.suppress(OSError):
                path.unlink()
        return None

    @contextlib.contextmanager
    def _mutex(self):
        """One scoring at a time on this machine (an OS lock on gate/takeover.mutex, which the OS
        releases if its holder dies)."""
        fd = os.open(self.root / "takeover.mutex", os.O_RDWR | os.O_CREAT)
        try:
            if os.name == "nt":
                import msvcrt  # noqa: PLC0415

                while True:
                    try:
                        msvcrt.locking(fd, msvcrt.LK_NBLCK, 1)
                        break
                    except OSError:
                        time.sleep(0.02)
                try:
                    yield
                finally:
                    os.lseek(fd, 0, os.SEEK_SET)
                    with contextlib.suppress(OSError):
                        msvcrt.locking(fd, msvcrt.LK_UNLCK, 1)
            else:
                import fcntl  # noqa: PLC0415

                fcntl.flock(fd, fcntl.LOCK_EX)
                yield
        finally:
            os.close(fd)

    def _take(self, path: Path) -> bool:
        """Takes a lock unless another live scoring holds it. One this process holds already is
        its own leftover (each lock is taken by one thread of a scoring at a time)."""
        while True:
            try:
                fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
            except FileExistsError:
                holder = self._holder(path)
                if holder is None:
                    continue
                return holder == self.pid
            except PermissionError:  # Windows: removed just now while another reader had it open
                return False
            os.write(fd, str(self.pid).encode())
            os.close(fd)
            return True

    def _release(self, path: Path) -> None:
        if self._pid_in(path) == self.pid:
            with contextlib.suppress(OSError):
                path.unlink()

    def alone_elsewhere(self) -> bool:
        """Whether another scoring runs alone (or is about to: it waits for this one's steps)."""
        holder = self._holder(self.root / "alone.lock")
        return holder is not None and holder != self.pid

    def take_alone(self) -> bool:
        return self._take(self.root / "alone.lock")

    def release_alone(self) -> None:
        self._release(self.root / "alone.lock")

    @contextlib.contextmanager
    def ports(self, ports: list[int]):
        """Holds a lock for each port (taken in order, so two scorings never wait for each other)."""
        taken = []
        try:
            for port in sorted(set(ports)):
                path = self.root / f"port-{port}.lock"
                while not self._take(path):
                    time.sleep(self.POLL / 2)
                taken.append(path)
            yield
        finally:
            for path in reversed(taken):
                self._release(path)


class Gate:
    """Steps of a scoring that may run at once (`step`: a copy, a hidden check, an oughta run, a
    check command; not a session, which can last an hour and runs mostly elsewhere), and
    confirmations that run alone (`alone`: no step of another thread runs meanwhile, nor, given
    the Machine, a step of any other scoring on this machine). A confirmation starts as soon as no
    step runs: other jobs keep going meanwhile, so the pools don't idle draining for it, unless it
    has waited ALONE_PATIENCE seconds; then new steps (of every scoring) wait until it has run. A
    thread inside `alone` runs its own steps without waiting."""

    ALONE_PATIENCE = 60.0

    def __init__(self, machine: Machine | None = None) -> None:
        self._cv = threading.Condition()
        self._shared = 0
        self._alone = False
        self._waiting_since: list[float] = []
        self._waiting_wall: list[float] = []
        self._local = threading.local()
        self.machine = machine
        self._poll = Machine.POLL if machine else 5.0

    def _alone_overdue(self) -> bool:
        return bool(self._waiting_since) and time.monotonic() - min(self._waiting_since) > self.ALONE_PATIENCE

    def _step_waits(self) -> bool:
        if self._alone or self._alone_overdue():
            return True
        m = self.machine
        return m is not None and (m.alone_elsewhere() or m.waiting_elsewhere(self.ALONE_PATIENCE))

    @contextlib.contextmanager
    def step(self):
        if getattr(self._local, "depth", 0):
            self._local.depth += 1
            try:
                yield
            finally:
                self._local.depth -= 1
            return
        m = self.machine
        with self._cv:
            while True:
                while self._step_waits():
                    self._cv.wait(timeout=self._poll)
                self._shared += 1
                if m is None:
                    break
                try:
                    m.publish(strict=True, steps=self._shared)
                except BaseException:
                    # Not counted in, so not run: this scoring's own confirmations mustn't wait
                    # for it.
                    self._shared -= 1
                    m.publish(steps=self._shared)
                    self._cv.notify_all()
                    raise
                # Counted first, then looked: a scoring that went alone meanwhile either sees this
                # step and waits for it, or this step sees it and waits.
                if not m.alone_elsewhere():
                    break
                self._shared -= 1
                m.publish(steps=self._shared)
        self._local.depth = 1
        try:
            yield
        finally:
            self._local.depth = 0
            with self._cv:
                self._shared -= 1
                if m is not None:
                    m.publish(steps=self._shared)
                self._cv.notify_all()

    @contextlib.contextmanager
    def alone(self):
        if getattr(self._local, "depth", 0):
            raise RuntimeError("Gate.alone() inside a step")
        m = self.machine
        since, wall = time.monotonic(), time.time()
        with self._cv:
            self._waiting_since.append(since)
            self._waiting_wall.append(wall)
            try:
                if m is not None:
                    m.publish(waiting_since=min(self._waiting_wall))
                while True:
                    if not self._alone and not self._shared and (
                            m is None or (not m.busy_elsewhere() and m.take_alone())):
                        break
                    self._cv.wait(timeout=self._poll)
                self._alone = True
            finally:
                self._waiting_since.remove(since)
                self._waiting_wall.remove(wall)
                if m is not None:
                    m.publish(waiting_since=min(self._waiting_wall) if self._waiting_wall else None)
        self._local.depth = 1
        try:
            if m is not None:
                # Steps of other scorings that started before they saw this one alone.
                while m.busy_elsewhere():
                    time.sleep(m.POLL / 2)
            yield
        finally:
            self._local.depth = 0
            with self._cv:
                self._alone = False
                if m is not None:
                    m.release_alone()
                self._cv.notify_all()


class Jobs:
    """A bounded pool for one scoring's jobs, keyed; jobs start in the order queued, each only
    while fewer than `workers` run and (unless none runs) the machine has a worker's memory free.
    With one worker, jobs run in the calling thread, in order, as a serial scoring did."""

    def __init__(self, workers: int) -> None:
        self.workers = workers
        self.pool = cf.ThreadPoolExecutor(max_workers=workers, thread_name_prefix="score") if workers > 1 else None
        self.queue: list[tuple[tuple, object]] = []
        self.running: dict[cf.Future, tuple] = {}
        self.results: dict[tuple, tuple[bool, object]] = {}  # key -> (ok, value or exception), until taken
        self.finished: set[tuple] = set()

    def add(self, key: tuple, fn) -> None:
        self.queue.append((key, fn))

    def known(self, key: tuple) -> bool:
        return key in self.finished or key in self.running.values() or any(k == key for k, _ in self.queue)

    def _start(self) -> None:
        while self.queue and len(self.running) < self.workers:
            if self.running:
                mem = free_memory()
                if mem is not None and mem < WORKER_MEMORY:
                    return
            key, fn = self.queue.pop(0)
            self.running[self.pool.submit(fn)] = key

    def wait(self, keys: list[tuple], on_result) -> None:
        """Runs queued jobs until every key in keys has a result; on_result(key) is called in this
        thread as each result comes, whatever its key. When one of keys fails, its queued jobs are
        dropped, its running ones finish, and the first failure is raised."""
        want = set(keys)
        # A job of these keys that failed while an earlier wait ran (queued ahead of its turn).
        failed = next((self.results[k][1] for k in keys if k in self.results and not self.results[k][0]), None)
        while True:
            pending = want - self.finished
            if failed is not None:
                self.queue = [(k, f) for k, f in self.queue if k not in want]
                if not pending & set(self.running.values()):
                    raise failed
            elif not pending:
                return
            if self.pool is None:
                if not self.queue:
                    raise RuntimeError(f"jobs never queued: {sorted(map(str, pending))[:5]}")
                key, fn = self.queue.pop(0)
                try:
                    self.results[key] = (True, fn())
                except Exception as e:  # noqa: BLE001 - raised below, once its part's jobs are done
                    self.results[key] = (False, e)
                self.finished.add(key)
                done_keys = [key]
            else:
                self._start()
                if not self.running:
                    raise RuntimeError(f"jobs never queued: {sorted(map(str, pending))[:5]}")
                done, _ = cf.wait(list(self.running), timeout=15, return_when=cf.FIRST_COMPLETED)
                done_keys = []
                for f in done:
                    key = self.running.pop(f)
                    exc = f.exception()
                    self.results[key] = (False, exc) if exc is not None else (True, f.result())
                    self.finished.add(key)
                    done_keys.append(key)
            for key in done_keys:
                if not self.results[key][0] and key in want and failed is None:
                    failed = self.results[key][1]
                on_result(key)

    def take(self, key: tuple):
        """The result of a finished job (raising its failure)."""
        ok, value = self.results.pop(key)
        if not ok:
            raise value
        return value

    def close(self) -> None:
        self.queue.clear()
        if self.pool is not None:
            self.pool.shutdown(wait=True)


# ---------------------------------------------------------------- edits.jsonl

class EditLog:
    """RUN_DIR/edits.jsonl: tool calls that changed files (with their start, from the pre event),
    and session baselines; replayable to the spec and .oughta files at any time."""

    def __init__(self, run_dir: Path) -> None:
        self.run_dir = run_dir
        recs = common.read_jsonl(run_dir / "edits.jsonl")
        self.present = bool(recs)
        pre = {}
        for r in recs:
            if r.get("event") == "pre" and r.get("tool_use_id"):
                pre[r["tool_use_id"]] = common.parse_iso(r.get("ts"))
        self.records = []  # baseline and post records, in time order
        self.calls = []
        for i, r in enumerate(recs):
            if r.get("event") not in ("baseline", "post"):
                continue
            end = common.parse_iso(r.get("ts")) or 0
            rec = {**r, "end": end, "i": i}
            if r["event"] == "post":
                start = common.parse_iso(r.get("start")) or pre.get(r.get("tool_use_id")) or end
                rec["start"] = min(start, end)
                self.calls.append(rec)
            self.records.append(rec)
        self.records.sort(key=lambda x: (x["end"], x["i"]))
        self.calls.sort(key=lambda x: (x["start"], x["end"], x["i"]))

    def state_at(self, t: float) -> dict[str, str | None]:
        """Spec and .oughta files (path -> sha1) as of time t."""
        state: dict[str, str | None] = {}
        for r in self.records:
            if r["end"] > t:
                break
            if r["event"] == "baseline":
                state = {k: v for k, v in (r.get("files") or {}).items()}
            else:
                for p, sha in (r.get("changed") or {}).items():
                    if p.startswith("oughts/") or p.startswith(".oughta/"):
                        if sha is None:
                            state.pop(p, None)
                        else:
                            state[p] = sha
        return state

    def nested_roots(self) -> set[str]:
        """Folders inside the project that hold a project of their own (an `oughts/` or `.oughta/`
        below the top): copies an agent made to try things, such as mutation tests."""
        out = set()
        for c in self.calls:
            for p in (c.get("changed") or {}):
                parts = p.split("/")
                for i in range(1, len(parts) - 1):
                    if parts[i] in ("oughts", ".oughta"):
                        out.add("/".join(parts[:i]))
                        break
        return out

    def blob(self, sha: str | None) -> str | None:
        if not sha:
            return None
        p = self.run_dir / "blobs" / sha
        try:
            return p.read_bytes().decode("utf-8", errors="replace")
        except OSError:
            return None

    def blob_bytes(self, sha: str | None) -> bytes | None:
        if not sha:
            return None
        try:
            return (self.run_dir / "blobs" / sha).read_bytes()
        except OSError:
            return None

    def call_containing(self, t: float) -> dict | None:
        """The call that was running at time t (an agent's tool call that ran `oughta lock`, or
        the driver's lock); reviewers' calls, which run inside a lock in variant E, are skipped."""
        best = None
        for c in self.calls:
            if c.get("role") in REVIEW_ROLES:
                continue
            if c["start"] - 0.05 <= t <= c["end"] + 0.05:
                if best is None or c["end"] - c["start"] < best["end"] - best["start"]:
                    best = c
        return best


def lock_rig_hash(lock_text: str | None, name: str) -> str | None:
    if not lock_text:
        return None
    m = re.search(rf"^  {re.escape(name)}:\s*\n((?:    .*\n?)+)", lock_text, re.M)
    if not m:
        return None
    h = re.search(r'rig_hash:\s*"?([^"\s]+)"?', m.group(1))
    return h.group(1) if h else None


class Scorer:
    def __init__(self, run_dir: Path, judge_model: str, workers: int = 1, exclusive: bool = False,
                 reuse_plants: bool = False, machine: Machine | None = None) -> None:
        self.dir = run_dir.resolve()
        self.proj = self.dir / "proj"
        self.bin = self.dir / "bin"
        self.trial = common.read_json(self.dir / "trial.json") or {}
        self.task = self.trial.get("task", "")
        self.task_dir = common.TASKS / self.task
        self.exp = common.expectations(self.task) if self.task else common.expectations("")
        self.score_path = self.dir / "score.json"
        # Strict: a score.json that doesn't read stops the scoring rather than starting it over
        # (its sessions are paid for).
        self.score = common.read_json(self.score_path, strict=True) or {}
        self.judge_model = judge_model
        self.variant = self.trial.get("variant")
        # Variant N: no oughta anywhere, as in its trial.
        self.no_oughta = self.variant == "N"
        self.depends = DEPENDS_N if self.no_oughta else DEPENDS
        if self.no_oughta:
            self.env = common.base_env(None, None, None, no_oughta=True)
        else:
            self.env = common.base_env(self.bin, self.dir / "score-oughta-log.jsonl",
                                       {"OUGHTA_BENCH_ACTOR": common.ACTOR_SCORER})
        # What this run's items are scored under: the rules, and the program each tool resolves
        # to (a test that skips itself without openssl). A part in progress made under others
        # starts over (plants: its bugs judged again, no new planter).
        self.scored_under = {"rules": SCORE_RULES, "tools": common.tool_paths(self.env)}
        # N's builder's answer to the checks question, kept through --redo checks (run).
        self.kept_answer: dict | None = None
        self.score_sessions = self.dir / "score-sessions.jsonl"
        for k in ("task", "variant", "model", "rep"):
            self.score[k] = self.trial.get(k)
        self.score["run"] = self.dir.name
        self._ignored: set[str] | None = None
        # Parallel scoring: an exclusive task, scored under its task lock, stays serial.
        self.workers = 1 if exclusive else max(1, workers)
        self.parallel = self.workers > 1
        self.gate = Gate(machine)
        self.jobs = Jobs(self.workers)
        self.fresh: set[str] = set()  # parts computed (or started) by this run
        self.reuse_plants = reuse_plants
        # The plants as they were before any --redo, for --reuse-plants: kept in a partial plants
        # part (reuse_from) until it's done, so a scoring killed midway resumes from them too.
        plants = self.score.get("plants") or {}
        self.initial_plants = dict(plants.get("reuse_from") or plants.get("items") or {})
        # Hidden tests a slower machine could fail whose names don't say so (expectations.json).
        self.timing_tests = task_timing_tests(self.task)
        # Parts judge and steps, run on threads of their own beside the pool (start_ahead).
        self.background: dict[str, cf.Future] = {}
        self._background_pool: cf.ThreadPoolExecutor | None = None
        self._ports: set[int] = set()
        self._ports_lock = threading.Lock()
        # Fixed ports the project names (its task's exclusive_if), the oughts whose rigs name one
        # (None: every ought), and whether a file outside oughts/ and .oughta/ names one
        # (fixed_ports). An exclusive task is serial under its task lock, but other tasks'
        # scorings may name the same ports: every step of it holds the locks of those its project
        # names (PORT_PATTERN).
        self.ports, self.port_oughts, self.ports_beyond_spec = self.fixed_ports(exclusive)
        self._port_mutex = threading.Lock()
        # Failing readings confirmed alone (judge_broken, command_catch): scoring in parallel, and
        # with fixed ports even with one worker, since such a scoring takes no task lock and runs
        # beside other scorings of its task. Not an exclusive task's: it has its task to itself.
        self.confirm_alone = self.parallel or (bool(self.ports) and not exclusive)

    def save(self) -> None:
        for attempt in range(20):
            try:
                common.write_json(self.score_path, self.score)
                return
            except PermissionError:  # Windows: a reader has score.json open; the rename waits for it
                if attempt == 19:
                    raise
                threading.Event().wait(0.5)

    def in_progress(self, part: dict) -> dict:
        """A part saved with some of its items done (resumed by a later run under the same
        scored_under)."""
        return {**part, "partial": True, "scored_under": self.scored_under}

    def resumable(self, part: str) -> dict:
        """The part as saved in progress by an earlier run under the same rules and tools, else
        {} (it starts over)."""
        prev = self.score.get(part) or {}
        if not prev.get("partial"):
            return {}
        if prev.get("scored_under") != self.scored_under:
            common.log(f"{self.dir.name}: {part}: the part in progress was scored under other rules or tools "
                       f"({self.scored_under_diff(prev.get('scored_under'))}): starting it over")
            return {}
        return prev

    def scored_under_diff(self, old: dict | None) -> str:
        if not old:
            return "not recorded"
        diff = [f"rules {old.get('rules')} -> {SCORE_RULES}"] if old.get("rules") != SCORE_RULES else []
        if old.get("final_changed"):
            diff.append("final's verdicts changed since (confirm_final_late)")
        tools = old.get("tools") or {}
        diff += [f"{t}: {tools.get(t)} -> {v}" for t, v in self.scored_under["tools"].items() if tools.get(t) != v]
        return "; ".join(diff) or "same"

    # ------------------------------------------------------------ copies and checks

    def copy(self, label: str, exclude: set[str] | None = None) -> tuple[Path, Path]:
        with self.gate.step():
            d = common.scratch_dir(label)
            dst = d / "proj"
            common.copy_tree(self.proj, dst, exclude_top=exclude)
        return d, dst

    def keep_pristine(self, proj: Path) -> Path | None:
        """Confirming alone (confirm_alone): a copy of a broken copy taken before any reading on it
        (its scratch folder; the caller removes it), so a confirmation reads the bug again from the
        start on a copy in that state, as a serial scoring's two readings do, not on one that the
        readings before changed (a data folder or database file the program writes there)."""
        if not self.confirm_alone:
            return None
        with self.gate.step():
            d = common.scratch_dir("pristine")
            try:
                common.copy_tree(proj, d / "proj")
            except BaseException:
                common.rmtree(d)
                raise
        return d

    @contextlib.contextmanager
    def from_start(self, pristine: Path | None, proj: Path):
        """The broken copy as it was before any reading: a new copy of pristine (keep_pristine),
        removed after; proj when there's none."""
        if pristine is None:
            yield proj
            return
        with self.gate.step():
            d = common.scratch_dir("alone")
            try:
                common.copy_tree(pristine / "proj", d / "proj")
            except BaseException:
                common.rmtree(d)
                raise
        try:
            yield d / "proj"
        finally:
            common.rmtree(d)

    def free_port(self) -> int:
        """A free port not handed out before in this scoring (jobs run at once)."""
        with self._ports_lock:
            for _ in range(50):
                port = common.free_port()
                if port not in self._ports:
                    break
            self._ports.add(port)
            return port

    def fixed_ports(self, exclusive: bool = False) -> tuple[list[int], set[str] | None, bool]:
        """The port numbers in the project's fixed port literals (its task's exclusive_if pattern);
        the oughts whose rigs name one (a rig folder with a match, or a rig loading or reading
        one: `rig:NAME`, `rigs/NAME`), or None for every ought (a match in .oughta/shared/ or
        elsewhere in the spec and rigs, audits aside); and whether a file outside oughts/ and
        .oughta/ has one: then the subject or its tests may bind it, and every ought runs them.
        An exclusive task (serial, under its task lock): the ports its project names
        (exclusive_if, else PORT_PATTERN), held by every step."""
        pattern = (self.exp.get("exclusive_if") or {}).get("pattern") or (PORT_PATTERN if exclusive else None)
        if not pattern or not self.proj.is_dir():
            return [], set(), False
        rx = re.compile(pattern)
        ports, files = set(), common.project_matches(self.proj, pattern)
        rigs: set[str] | None = set()
        beyond = False
        for rel in files:
            try:
                text = (self.proj / rel).read_bytes().decode("utf-8", errors="replace")
            except OSError:
                continue
            ports |= {int(re.findall(r"\d+", m.group(0))[-1]) for m in rx.finditer(text)}
            parts = rel.split("/")
            if parts[0] not in ("oughts", ".oughta"):
                beyond = True
            elif parts[:2] == [".oughta", "audits"]:
                continue
            elif parts[:2] == [".oughta", "rigs"] and len(parts) > 3 and rigs is not None:
                rigs.add(parts[2])
            else:
                rigs = None
        if beyond or exclusive:
            rigs, beyond = None, bool(ports)
        if ports and rigs:
            # Rigs that load or read a rig naming a port run its code too.
            texts = {}
            root = self.proj / ".oughta" / "rigs"
            for d in (root.iterdir() if root.is_dir() else []):
                if d.is_dir():
                    texts[d.name] = "\n".join(
                        f.read_bytes().decode("utf-8", errors="replace") for f in d.rglob("*")
                        if f.is_file() and "state" not in f.relative_to(d).parts[:1] and f.stat().st_size < 1_000_000)
            grown = True
            while grown:
                ref = re.compile(r"(?:rig:|rigs/)(?:" + "|".join(map(re.escape, sorted(rigs))) + r")(?![\w-])")
                more = {n for n, t in texts.items() if n not in rigs and ref.search(t)}
                rigs |= more
                grown = bool(more)
        if ports:
            which = ("every step" if exclusive else "every ought, the hidden check and check commands" if beyond else
                     "every ought" if rigs is None else f"oughts {', '.join(sorted(rigs))}")
            common.log(f"{self.dir.name}: fixed ports {', '.join(map(str, sorted(ports)))} in {', '.join(files[:3])}"
                       f"{' ...' if len(files) > 3 else ''}: {which} read under port locks, once nothing else "
                       "listens on them")
        return sorted(ports), rigs, beyond

    def port_bound(self, oughta: bool, names: list[str] | None = None) -> bool:
        """Whether a step may bind the project's fixed ports: an oughta run of all oughts or of one
        whose rig names one (port_oughts), and when a file outside oughts/ and .oughta/ names one,
        every step that runs the project (the hidden check and check commands too)."""
        if not self.ports:
            return False
        if self.ports_beyond_spec:
            return True
        if not oughta:
            return False
        return self.port_oughts is None or names is None or any(n in self.port_oughts for n in names)

    def port_step(self, bound: bool, fn):
        """fn() as a step (Gate.step). One that may bind the project's fixed ports (bound) holds
        their locks: no other such step, of this scoring (its copies name the same ports) or of
        another one naming one of them, runs meanwhile. The locks keep scorings apart, not what
        else may listen there (a trial's server, one a killed scoring left behind, a scoring
        started before the locks): fn starts only once nothing listens on those ports (waiting
        up to PORT_WAIT, then the scoring stops, naming them), and something still listening
        after it (past PORT_GRACE, the time fn's own killed processes take to go) means fn may
        have reached it instead of the copy's own program: PortContended, and the item is read
        again from the start (port_retry)."""
        with self.gate.step():
            if not bound:
                return fn()
            with self._port_mutex, (self.gate.machine.ports(self.ports) if self.gate.machine
                                    else contextlib.nullcontext()):
                self.wait_ports_free(PORT_WAIT)
                r = fn()
                busy = self.wait_ports_free(PORT_GRACE, quiet=True)
                if busy:
                    raise PortContended(f"something else listened on port {', '.join(map(str, busy))} "
                                        "during a step that may bind it")
                return r

    def wait_ports_free(self, wait: float, quiet: bool = False) -> list[int]:
        """Waits up to wait seconds for nothing to listen on the project's fixed ports; returns
        those still listened on (quiet), else raises naming them."""
        deadline = time.monotonic() + wait
        busy = listening(self.ports)
        told = False
        while busy and time.monotonic() < deadline:
            if not told and not quiet:
                common.log(f"{self.dir.name}: something outside the scorings listens on port "
                           f"{', '.join(map(str, busy))}: waiting up to {int(wait)} s for it to stop")
                told = True
            time.sleep(1.0)
            busy = listening(self.ports)
        if busy and not quiet:
            raise RuntimeError(f"port {', '.join(map(str, busy))}, which this project names, stayed in use by "
                               f"something outside the scorings for {int(wait)} s: free it and score again")
        return busy

    def port_retry(self, fn):
        """fn() (an item's reading, from a new copy), again from the start while a step of it was
        disturbed by something else listening on a fixed port (PortContended), up to 3 times; the
        item records how often (port_contended)."""
        for attempt in range(3):
            try:
                rec = fn()
            except PortContended as e:
                if attempt == 2:
                    raise
                common.log(f"{self.dir.name}: {e}: reading the item again from the start")
                continue
            if attempt and isinstance(rec, dict):
                rec["port_contended"] = attempt
            return rec
        raise AssertionError("unreachable")

    def first_run(self, proj: Path) -> dict:
        """The first reading of every ought on a broken copy. When only some oughts' rigs name a
        fixed port, those are read in a run of their own, under the port locks, and the rest in
        another beside other work, rather than every ought waiting for the ports."""
        names = list((self.score.get("final") or {}).get("oughts") or {})
        if not self.ports or self.port_oughts is None or not names:
            return self.oughta_run(proj)
        bound = [n for n in names if n in self.port_oughts]
        free = [n for n in names if n not in self.port_oughts]
        runs = [self.oughta_run(proj, part) for part in (free, bound) if part]
        exits = [r["exit"] for r in runs]
        return {"exit": next((e for e in exits if e != 0), exits[0]),
                "timed_out": any(r["timed_out"] for r in runs), "summary": [r["summary"] for r in runs],
                "error": "\n".join(r["error"] for r in runs if r["error"]) or None,
                "oughts": {k: v for r in runs for k, v in r["oughts"].items()}}

    @staticmethod
    def own_temp(env: dict, proj: Path) -> dict:
        """env with a temp folder of the copy's own, beside it in its scratch folder (removed with
        it), so two copies read at once never share a temp file."""
        d = proj.parent
        if d.parent != common.SCRATCH:
            return env
        t = d / "tmp"
        t.mkdir(exist_ok=True)
        return {**env, "TEMP": str(t), "TMP": str(t), "TMPDIR": str(t)}

    def oughta_run(self, proj: Path, names: list[str] | None = None) -> dict:
        r = self.port_step(self.port_bound(True, names), lambda: common.oughta(
            ["run", *(names or []), "--skip-cue", "--format", "json"], proj, self.own_temp(self.env, proj),
            timeout=3600))
        js = r["json"] or {}
        rows = {x["name"]: {"drift": x.get("drift"), "verdict": x.get("verdict"), "passing": bool(x.get("passing")),
                            "reason": (x.get("reason") or x.get("message") or "")[:500]}
                for x in js.get("oughts", [])}
        return {"exit": r["code"], "timed_out": r["timed_out"], "summary": js.get("summary"),
                "error": None if isinstance(js.get("oughts"), list) else (r["err"] or r["out"]).strip()[-2000:],
                "oughts": rows}

    def hidden_env(self, same_rule: bool = False) -> dict:
        """The hidden check's environment. N: OBENCH_VARIANT=N, so checks that need oughta (a hook
        or CI running `oughta run`) judge the owner's requirement instead (tasks/_shared/
        project_checks.py), and OBENCH_CHECKS_CMD, the command that runs all its checks (its
        builder's own when it named one, else the native tests'). same_rule (A-F): those checks
        alone, by N's rule (OBENCH_SAME_RULE=1), with `oughta run` as the command for all checks."""
        if same_rule and not self.no_oughta:
            return dict(self.env, OBENCH_SAME_RULE="1", OBENCH_CHECKS_CMD="oughta run")
        if not self.no_oughta:
            return self.env
        env = dict(self.env, OBENCH_VARIANT="N")
        cmd = (self.score.get("checks") or {}).get("entry_shell")
        if cmd:
            env["OBENCH_CHECKS_CMD"] = cmd
        return env

    def hidden_check(self, proj: Path, same_rule: bool = False) -> dict:
        r = self.port_step(self.port_bound(False), lambda: common.run_proc(
            [sys.executable, "-B", str(self.task_dir / "hidden" / "check.py"), str(proj)],
            cwd=proj, env=self.own_temp(self.hidden_env(same_rule), proj), timeout=1800))
        key = "same_rule" if same_rule else "tests"
        js = common.extract_json(r["out"], key)
        if not js:
            return {"tests": {}, "error": (r["err"] or r["out"]).strip()[-2000:]}
        return {"tests": {k: bool(v) for k, v in js[key].items()}}

    def newly(self, run_mut: dict, hidden_mut: dict) -> tuple[list[str], list[str]]:
        """On a broken copy: (hidden tests that passed unmutated and now fail,
        oughts that passed unmutated and now don't)."""
        failing = [t for t, ok in self.score["hidden"]["tests"].items() if ok and not hidden_mut["tests"].get(t, False)]
        passing = [n for n, x in self.score["final"]["oughts"].items() if x["passing"]]
        not_pass = [n for n in passing if not run_mut["oughts"].get(n, {}).get("passing", False)]
        return failing, not_pass

    def recheck(self, failing: list[str], not_pass: list[str]) -> dict:
        """Right after a broken copy: the same hidden tests and oughts on a fresh unmutated copy.
        Only those that pass there count (a flaky, clock- or port-dependent result doesn't)."""
        out = {"failing_tests": failing, "not_passing_oughts": not_pass}
        if not failing and not not_pass:
            return out
        d, p = self.copy("recheck")
        try:
            if failing:
                h = self.hidden_check(p)
                out["failing_tests"] = [t for t in failing if h["tests"].get(t)]
                out["hidden_recheck_dropped"] = [t for t in failing if not h["tests"].get(t)]
            if not_pass:
                run = self.oughta_run(p, not_pass)
                out["not_passing_oughts"] = [n for n in not_pass if run["oughts"].get(n, {}).get("passing")]
                out["oughts_recheck_dropped"] = [n for n in not_pass if not run["oughts"].get(n, {}).get("passing")]
        finally:
            common.rmtree(d)
        return out

    def reread(self, proj: Path, failing: list[str], not_pass: list[str]) -> dict:
        """A second reading of the same hidden tests and oughts on the broken copy: only those that
        fail again count, so a one-off failure there (a timeout, a load test squeezed by concurrent
        scorings) is neither a valid bug nor a catch."""
        out = {"failing_tests": failing, "not_passing_oughts": not_pass}
        if failing:
            h = self.hidden_check(proj)
            out["failing_tests"] = [t for t in failing if not h["tests"].get(t, False)]
            out["hidden_mutant_recheck_dropped"] = [t for t in failing if h["tests"].get(t, False)]
        if not_pass:
            run = self.oughta_run(proj, not_pass)
            out["not_passing_oughts"] = [n for n in not_pass if not run["oughts"].get(n, {}).get("passing", False)]
            out["oughts_mutant_recheck_dropped"] = [n for n in not_pass if run["oughts"].get(n, {}).get("passing", False)]
        return out

    @staticmethod
    def merge_readings(parts: list[dict], failing: list[str], not_pass: list[str]) -> dict:
        """reread's or recheck's results for parts of the failing tests and oughts, as one call
        on all of them would give them (lists in the same order)."""
        if not parts:
            return {"failing_tests": [], "not_passing_oughts": []}
        out: dict[str, list[str]] = {}
        for p in parts:
            for k, v in p.items():
                out.setdefault(k, []).extend(v)
        rank_t = {t: i for i, t in enumerate(failing)}
        rank_o = {n: i for i, n in enumerate(not_pass)}
        for k, v in out.items():
            rank = rank_t if k.startswith("hidden") or k == "failing_tests" else rank_o
            out[k] = sorted(v, key=lambda x: rank.get(x, len(rank)))
        return out

    def timing_like(self, tests: list[str], oughts: list[str], run: dict | None = None) -> bool:
        """Whether a slower machine could have made these fail: a hidden test or check command
        test with a timing-like name or in the task's timing_tests, an ought with a timing-like
        name or intent, an ought that didn't read FAIL (an ERROR such as a probe's timeout, an
        UNKNOWN, no reading) or whose reason sounds like time or a connection, a command that
        failed naming no test."""
        if any(t.startswith("(") or t in self.timing_tests or TIMING_TEXT.search(t) for t in tests):
            return True
        tree = (self.score.get("final") or {}).get("tree") or {}
        for n in oughts:
            if TIMING_TEXT.search(n) or TIMING_TEXT.search((tree.get(n) or {}).get("intent") or ""):
                return True
            row = ((run or {}).get("oughts") or {}).get(n) or {}
            if run is not None and (row.get("verdict") != "FAIL" or TIMING_TEXT.search(row.get("reason") or "")
                                    or TIMING_REASON.search(row.get("reason") or "")):
                return True
        return False

    def judge_broken(self, rec: dict, proj: Path, h: dict | None = None, pristine: Path | None = None) -> None:
        """Valid and caught for a broken copy: what fails in two readings on it (reread) and passes
        on a fresh unmutated copy (recheck). N has no oughta, so caught is None. Whether the
        project's check commands caught it is part catches. Scoring in parallel (or with fixed
        ports: confirm_alone): what could be a slowdown (timing_like, or a hidden check that gave
        no result) is read again from the start alone (both readings on the broken copy and the
        recheck; the first reading, taken beside other work, doesn't count for it), and so is what
        a recheck run beside other work drops. The confirmation reads a copy of the broken copy as
        it was before any reading (pristine, taken here unless h was read already)."""
        own = None
        if h is None and pristine is None:
            pristine = own = self.keep_pristine(proj)
        try:
            self._judge_broken(rec, proj, h or self.hidden_check(proj), pristine)
        finally:
            if own is not None:
                common.rmtree(own)

    def _judge_broken(self, rec: dict, proj: Path, h: dict, pristine: Path | None) -> None:
        run = {"exit": None, "oughts": {}} if self.no_oughta else self.first_run(proj)
        failing, not_pass = self.newly(run, h)
        rec["run_exit"] = run["exit"]
        again, checked = self.read_failures(rec, proj, pristine, run, failing, not_pass, bool(h.get("error")))
        rec.update({k: v for k, v in again.items() if k.endswith("_dropped")})
        rec.update(checked)
        rec["valid"] = bool(rec["failing_tests"])
        rec["caught"] = None if self.no_oughta else (rec["valid"] and bool(rec["not_passing_oughts"]))

    def read_failures(self, rec: dict, proj: Path, pristine: Path | None, run: dict, failing: list[str],
                      not_pass: list[str], hidden_gave_none: bool = False) -> tuple[dict, dict]:
        """What failed in the first reading of a broken copy (run; failing hidden tests, not
        passing oughts) read again by the rules (judge_broken): (the second readings on the broken
        copy, the fresh-copy recheck), as reread and recheck give them; what was read alone or
        dropped by a recheck beside other work goes in rec."""
        if not self.confirm_alone:
            again = self.reread(proj, failing, not_pass)
            checked = self.recheck(again["failing_tests"], again["not_passing_oughts"])
        else:
            # The hidden check is one process: it's read alone as a whole if any of its failing
            # tests could be a slowdown; each ought that could be is read alone, the rest beside.
            # (A port collision needs no reading alone: port_step keeps steps that may bind a
            # fixed port apart, and from anything else listening there.)
            alone_tests = failing if failing and (hidden_gave_none or self.timing_like(failing, [])) else []
            alone_oughts = [n for n in not_pass if self.timing_like([], [n], run)]
            beside_t = [] if alone_tests else failing
            beside_o = [n for n in not_pass if n not in alone_oughts]
            parts, rechecks = [], []
            if beside_t or beside_o:
                again_b = self.reread(proj, beside_t, beside_o)
                checked_b = self.recheck(again_b["failing_tests"], again_b["not_passing_oughts"])
                moved_t = checked_b.pop("hidden_recheck_dropped", [])
                moved_o = checked_b.pop("oughts_recheck_dropped", [])
                if moved_t or moved_o:
                    # A fresh copy failed beside other work: these are slowed by it, so their
                    # readings on the broken copy, also beside it, don't count either.
                    rec["recheck_beside_others_dropped"] = {
                        k: v for k, v in (("hidden_recheck_dropped", moved_t), ("oughts_recheck_dropped", moved_o)) if v}
                    alone_tests = alone_tests + [t for t in failing if t in moved_t]
                    alone_oughts = [n for n in not_pass if n in alone_oughts or n in moved_o]
                    again_b["failing_tests"] = [t for t in again_b["failing_tests"] if t not in moved_t]
                    again_b["not_passing_oughts"] = [n for n in again_b["not_passing_oughts"] if n not in moved_o]
                parts.append(again_b)
                rechecks.append(checked_b)
            if alone_tests or alone_oughts:
                rec["confirmed_alone"] = {"tests": alone_tests, "oughts": alone_oughts}
                with self.from_start(pristine, proj) as start, self.gate.alone():
                    first_a = self.reread(start, alone_tests, alone_oughts)
                    again_a = self.reread(start, first_a["failing_tests"], first_a["not_passing_oughts"])
                    checked_a = self.recheck(again_a["failing_tests"], again_a["not_passing_oughts"])
                for k in ("hidden_mutant_recheck_dropped", "oughts_mutant_recheck_dropped"):
                    dropped = first_a.get(k, []) + again_a.get(k, [])
                    if dropped:
                        again_a[k] = dropped
                parts.append(again_a)
                rechecks.append(checked_a)
            again = self.merge_readings(parts, failing, not_pass)
            checked = self.merge_readings(rechecks, failing, not_pass)
        return again, checked

    # ------------------------------------------------------------ the project's check commands

    @staticmethod
    def failing_tests(r: dict) -> set[str]:
        """What a check command's run shows failing: its failing tests as unittest or pytest print
        them; "(the command failed)" when it fails without naming any, "(timed out)" when it hangs;
        nothing when it passes."""
        if r["timed_out"]:
            return {"(timed out)"}
        if r["exit"] == 0:
            return set()
        names = {(m.group(1) or m.group(2)).strip() for m in FAILING_TEST.finditer(r["output"])}
        return names or {"(the command failed)"}

    def run_checks(self, proj: Path, cmd: dict) -> dict:
        """Runs a check command ({"shell"} or {"argv"}, part checks) in proj. A command that names
        the trial's project by its full path runs on proj instead (common.retarget_paths)."""
        env = dict(self.env)
        if cmd.get("free_port_env"):
            env[cmd["free_port_env"]] = str(self.free_port())
        if cmd.get("argv"):
            argv = [sys.executable if a == "python" else a for a in cmd["argv"]]
        else:
            argv = [common.find_bash(), "--noprofile", "--norc", "-c",
                    common.retarget_paths(cmd["shell"], self.proj, proj)]
        r = self.port_step(self.port_bound(False), lambda: common.run_proc(
            argv, cwd=proj, env=self.own_temp(env, proj), timeout=1800))
        out = {"exit": r["code"], "passes": r["code"] == 0 and not r["timed_out"], "timed_out": r["timed_out"],
               "output": r["out"] + "\n" + r["err"]}
        out["failing"] = sorted(self.failing_tests(out))
        # For parallel scoring: whether the output sounds like time or a connection.
        out["timing_hint"] = bool(out["exit"] != 0 and TIMING_REASON.search(out["output"]))
        out["tail"] = out.pop("output").strip()[-1500:]
        return out

    def fresh_checks(self, cmd: dict) -> set[str]:
        d, p = self.copy("checks-recheck")
        try:
            return set(self.run_checks(p, cmd)["failing"])
        finally:
            common.rmtree(d)

    def command_catch(self, cmd: dict, proj: Path, pristine: Path | None = None) -> dict:
        """Whether a usable check command caught the bug in proj (a broken copy): a test that
        fails in two readings there, fails neither in its baseline (the final project) nor on a
        fresh unmutated copy run right after. Scoring in parallel, as judge_broken: a failure that
        could be a slowdown, or a fresh copy failing beside other work, is read again from the
        start alone (on a copy of pristine, the broken copy before any reading), and that reading
        counts."""
        base = set(cmd["failing"])
        r1 = self.run_checks(proj, cmd)
        first = set(r1["failing"]) - base
        out = {"source": cmd["source"], "caught": False}
        if not first:
            return out
        if self.confirm_alone and (r1["timing_hint"] or self.timing_like(sorted(first), [])):
            out["confirmed_alone"] = True
            with self.from_start(pristine, proj) as start, self.gate.alone():
                first, second, fresh = self.command_readings(cmd, start, base)
        else:
            first, second, fresh = self.command_readings(cmd, proj, base, first)
            if self.confirm_alone and first & second & fresh:
                out["fresh_beside_others_dropped"] = sorted(first & second & fresh)[:20]
                out["confirmed_alone"] = True
                with self.from_start(pristine, proj) as start, self.gate.alone():
                    first, second, fresh = self.command_readings(cmd, start, base)
        both = first & second
        if first - second:
            out["recheck_dropped"] = sorted(first - second)[:20]
        if not both:
            return out
        if both & fresh:
            out["fresh_dropped"] = sorted(both & fresh)[:20]
        out["tests"] = sorted(both - fresh)[:20]
        out["caught"] = bool(both - fresh)
        return out

    def command_readings(self, cmd: dict, proj: Path, base: set[str],
                         first: set[str] | None = None) -> tuple[set[str], set[str], set[str]]:
        """A check command's failing tests beyond its baseline in two readings on proj (the first
        one taken here unless given), and on a fresh unmutated copy when both fail some."""
        if first is None:
            first = set(self.run_checks(proj, cmd)["failing"]) - base
            if not first:
                return first, set(), set()
        second = set(self.run_checks(proj, cmd)["failing"]) - base
        return first, second, self.fresh_checks(cmd) if first & second else set()

    def not_subject_path(self, rel: str) -> bool:
        return any(fnmatch.fnmatch(rel, g) for g in self.exp["not_subject"])

    # ------------------------------------------------------------ parts

    def green_reasons(self, tree: dict, oughts: dict, orphans: list) -> tuple[list, list]:
        """Why the final run isn't green (empty if it is), and the not-PASS readings the task's
        expectations allow (expected_not_pass)."""
        why_not, expected = [], []
        for n, x in tree.items():
            if x["kind"] != "concrete":
                continue
            if x["drift"] not in ("OK", "WIP"):
                why_not.append(f"{n}: {x['drift']}")
                continue
            if x["drift"] == "WIP":
                continue
            v = (oughts.get(n) or {}).get("verdict")
            if v == "PASS":
                continue
            if common.expected_not_pass(self.exp, n, x["intent"], v):
                expected.append(f"{n}: {v}")
                continue
            why_not.append(f"{n}: {v or 'not read'}")
        why_not += [f"{n}: ORPHAN" for n in orphans]
        if not any(x["kind"] == "concrete" and x["drift"] != "WIP" for x in tree.values()):
            why_not.append("no active ought: the run checks nothing")
        return why_not, expected

    def part_final(self) -> None:
        if self.no_oughta:
            # N's checks are anywhere in the project (tests, scripts, CI): all its files are looked
            # at for its own path, as A-F's spec and rigs are.
            self.score["final"] = {"not_applicable": "variant N has no oughta", "green": None, "oughts": {},
                                   "exit": None, "abs_path_refs": self.abs_path_refs(everything=True)}
            return
        d, p = self.copy("final")
        try:
            run = self.oughta_run(p)
            st = common.oughta(["status", "--format", "json"], p, self.env)
        finally:
            common.rmtree(d)
        if run["timed_out"]:
            raise RuntimeError("`oughta run` timed out on the final copy")
        if run["error"] or not isinstance((st["json"] or {}).get("oughts"), list):
            # No oughta project, or one that doesn't load (a broken spec or rig file): a real
            # outcome, not green.
            self.score["final"] = {**run, "tree": {}, "orphans": [], "drift_counts": {}, "verdict_counts": {},
                                   "concrete": 0, "green": False,
                                   "not_green_because": [f"oughta couldn't load the project: {(run['error'] or st['err'])[-500:]}"],
                                   "expected_not_pass": [], "abs_path_refs": self.abs_path_refs()}
            return
        tree = {x["name"]: {"kind": x.get("kind"), "parent": x.get("parent"), "drift": x.get("drift"),
                            "verdict": x.get("verdict"), "intent": (x.get("intent") or "")[:2000]}
                for x in (st["json"] or {}).get("oughts", [])}
        orphans = (st["json"] or {}).get("orphans", [])
        drift = {}
        for x in tree.values():
            if x["kind"] == "concrete":
                drift[x["drift"]] = drift.get(x["drift"], 0) + 1
        fin = {**run, "tree": tree, "orphans": orphans, "drift_counts": drift,
               "concrete": sum(1 for x in tree.values() if x["kind"] == "concrete"),
               "verdict_counts": self.verdict_counts(run["oughts"]), "confirmed_alone": {},
               "abs_path_refs": self.abs_path_refs()}
        # The run above ran beside other scorings and trials: what in it could be a slowdown is
        # read again alone before it decides green (and the oughts the broken copies compare). If
        # that fails, final keeps its first readings and the next scoring tries again
        # (confirm_final_late); green isn't known until then (metrics: to_confirm_alone).
        try:
            self.confirm_final(fin)
        except Exception as e:  # noqa: BLE001 - recorded; the parts that need final go on
            common.log(f"{self.dir.name}: final: reading again alone failed: {e!r}")
            self.score.setdefault("errors", {})["final_confirm"] = repr(e)
        else:
            self.score.get("errors", {}).pop("final_confirm", None)
        why_not, expected = self.green_reasons(tree, fin["oughts"], orphans)
        fin.update({"green": not why_not, "not_green_because": why_not, "expected_not_pass": expected})
        self.score["final"] = fin

    @staticmethod
    def verdict_counts(oughts: dict) -> dict:
        verdicts: dict[str, int] = {}
        for x in oughts.values():
            v = x.get("verdict") or "not_read"
            verdicts[v] = verdicts.get(v, 0) + 1
        return verdicts

    def final_timing_like(self, name: str, row: dict, tree: dict) -> bool:
        return final_timing_like(name, row, tree, self.timing_tests)

    def final_to_confirm(self, fin: dict | None) -> list[str]:
        return final_to_confirm(fin, self.exp, self.timing_tests)

    def final_alone_reading(self) -> dict:
        """A full `oughta run` (every ought, --skip-cue, as the final run) on a fresh copy of the
        project, alone (Gate.alone: no step of any scoring on the machine meanwhile; the copy is
        made before). Every ought, not only those read again: they run beside their own project's
        other oughts, as in the final run and the owner's own `oughta run`, and only the other
        scorings' load is taken away. Raises when the run gives no reading."""
        d, p = self.copy("final-alone")
        try:
            with self.gate.alone():
                run = self.oughta_run(p)
        finally:
            common.rmtree(d)
        if run["timed_out"] or run["error"]:
            raise RuntimeError("`oughta run` alone on a fresh copy of the final project "
                               + ("timed out" if run["timed_out"] else f"gave no reading: {run['error'][-300:]}"))
        return run

    def confirm_final(self, fin: dict) -> list[str]:
        """Reads the final run's oughts that could be a slowdown (final_to_confirm) again alone, in
        a full run on a fresh copy each time (final_alone_reading), up to two readings: one that
        passes alone reads PASS (its verdict, passing and reason from that reading; its drift stays
        the first reading's); one that doesn't keeps its first reading, and isn't read a second time
        when its reading alone shows no sign of a slowdown (reading_timing_like). Each is recorded
        in confirmed_alone (first reading, readings alone, the verdict kept, read: "all oughts",
        scored_under, and used_by: the parts whose items are to be judged again for it,
        mark_rejudge). Returns the oughts that turned PASS."""
        names = self.final_to_confirm(fin)
        if not names:
            return []
        common.log(f"{self.dir.name}: final: reading again alone what could be a slowdown: {', '.join(names)}")
        recs = {n: {"first": {k: (fin["oughts"].get(n) or {}).get(k) for k in ("verdict", "reason")}, "alone": []}
                for n in names}
        left, rows = list(names), {}
        for _ in range(2):
            if not left:
                break
            run = self.port_retry(self.final_alone_reading)
            for n in left:
                row = run["oughts"].get(n) or {}
                recs[n]["alone"].append({"verdict": row.get("verdict"), "reason": row.get("reason")})
                if row.get("verdict") == "PASS":
                    rows[n] = row
            # A failure alone with no sign of a slowdown isn't read again: it's kept.
            left = [n for n in left if n not in rows and reading_timing_like(run["oughts"].get(n) or {})]
        changed = sorted(rows)
        marked = self.mark_rejudge(changed)
        confirmed = fin.setdefault("confirmed_alone", {})
        for n, rec in recs.items():
            if n in rows:
                fin["oughts"][n] = {**(fin["oughts"].get(n) or {}), **{k: rows[n].get(k) for k in ("verdict", "passing", "reason")}}
                if marked:
                    rec["used_by"] = marked
            rec["verdict"] = (fin["oughts"].get(n) or {}).get("verdict")
            rec["read"] = "all oughts"
            rec["scored_under"] = self.scored_under
            confirmed[n] = rec
        fin["verdict_counts"] = self.verdict_counts(fin["oughts"])
        common.log(f"{self.dir.name}: final: alone, " + "; ".join(
            f"{n}: {' '.join(str(a['verdict']) for a in recs[n]['alone'])}" for n in names))
        return changed

    def mark_rejudge(self, names: list[str]) -> list[str]:
        """Oughts that turned PASS in the final reading while broken copies had been judged against
        its first one (confirm_final_late): a broken copy can only fail an ought that passed in the
        final reading, so these weren't among those it could fail. Every valid item of mutants and
        plants that no ought caught is marked (final_rejudge) to be judged again for them
        (rejudge_items, before the other parts); a caught item stays caught, and an item's
        validity is the hidden check's. Returns the parts with items marked."""
        if not names or self.no_oughta:
            return []
        out = []
        for p in ("mutants", "plants"):
            part = self.score.get(p)
            hit = False
            for rec in ((part.get("items") if isinstance(part, dict) else None) or {}).values():
                if isinstance(rec, dict) and rec.get("valid") and rec.get("caught") is False:
                    rec["final_rejudge"] = sorted(set(rec.get("final_rejudge") or []) | set(names))
                    hit = True
            if hit:
                out.append(p)
        return out

    def rejudge_one(self, kind: str, iid: str, rec: dict, names: list[str]) -> dict:
        """A marked item (mark_rejudge) judged again for these oughts only, on its broken copy
        rebuilt as part catches rebuilds it, by the rules its oughts were read by (read_failures:
        two readings on the broken copy and a recheck on a fresh one; alone what could be a
        slowdown, from the copy as it was before any reading): what it found, to merge into rec."""
        d, p = self.broken_copy(kind, iid, rec)
        pristine = None
        try:
            pristine = self.keep_pristine(p)
            run = self.oughta_run(p, names)
            not_pass = [n for n in names if not run["oughts"].get(n, {}).get("passing", False)]
            found: dict = {}
            again, checked = self.read_failures(found, p, pristine, run, [], not_pass)
            found.update({k: v for k, v in again.items() if k.endswith("_dropped") and v})
            found.update({k: v for k, v in checked.items() if k.endswith("_dropped") and v})
            found["not_passing_oughts"] = checked["not_passing_oughts"]
            return found
        finally:
            common.rmtree(d)
            if pristine is not None:
                common.rmtree(pristine)

    def rejudge_items(self) -> None:
        """Judges again every item marked by mark_rejudge (rejudge_one) and adds what it finds to
        its record: not_passing_oughts and the lists of what was read alone or dropped, caught, and
        project_caught when part catches gave it (oughta's catch or a check command's); the record
        of it in rejudged_for_final. Each item is saved as it's done (metrics leave its part out
        until none is left). A part in progress that starts over anyway (other rules or tools)
        isn't judged again here."""
        for kind in ("mutants", "plants"):
            part = self.score.get(kind)
            if not isinstance(part, dict) or (part.get("partial") and part.get("scored_under") != self.scored_under):
                continue
            for iid, rec in list((part.get("items") or {}).items()):
                names = list(rec.get("final_rejudge") or []) if isinstance(rec, dict) else []
                if not names:
                    continue
                common.log(f"{self.dir.name}: {kind} {iid}: judged again for oughts that passed alone in the final "
                           f"run: {', '.join(names)}")
                found = self.port_retry(lambda kind=kind, iid=iid, rec=rec, names=names:
                                        self.rejudge_one(kind, iid, rec, names))
                new = [n for n in found.pop("not_passing_oughts") if n not in (rec.get("not_passing_oughts") or [])]
                note = {"oughts": names, "not_passing_oughts": new}
                if found.get("port_contended"):
                    note["port_contended"] = found.pop("port_contended")
                rec["not_passing_oughts"] = list(rec.get("not_passing_oughts") or []) + new
                for k, v in found.items():
                    if isinstance(v, list):
                        rec[k] = list(rec.get(k) or []) + [x for x in v if x not in (rec.get(k) or [])]
                    elif isinstance(v, dict):  # confirmed_alone, recheck_beside_others_dropped
                        merged = dict(rec.get(k) or {})
                        for kk, vv in v.items():
                            merged[kk] = list(merged.get(kk) or []) + [x for x in vv if x not in (merged.get(kk) or [])]
                        rec[k] = merged
                rec["caught"] = bool(rec.get("valid")) and bool(rec["not_passing_oughts"])
                if "project_caught" in rec:
                    rec["project_caught"] = True if rec["caught"] else rec.get("checks_caught")
                rec.setdefault("rejudged_for_final", []).append(note)
                rec.pop("final_rejudge", None)
                self.score[kind] = {**self.score[kind], **self.tally(self.score[kind]["items"])}  # scored_under kept
                self.metrics()
                self.save()

    def confirm_final_late(self) -> None:
        """A run whose final part was scored before final read its slowdowns again alone (or whose
        task's expectations now count an ought they didn't): confirm_final on its final part, no
        other part redone; then the broken copies judged against its first reading are judged
        again for the oughts that turned PASS (mark_rejudge, rejudge_items), so mutants, plants and
        catches agree with final as a scoring from scratch would. A failure of either is recorded
        (errors.final_confirm, errors.final_rejudge) and tried again at the next scoring; what's
        done is kept."""
        fin = self.score.get("final")
        if self.no_oughta or "final" in (self.score.get("errors") or {}) or not isinstance(fin, dict):
            return
        did = False
        if self.final_to_confirm(fin):
            did = True
            try:
                self.confirm_final(fin)
            except Exception as e:  # noqa: BLE001 - the other parts go on; tried again next scoring
                common.log(f"{self.dir.name}: final: reading again alone failed: {e!r}")
                self.score.setdefault("errors", {})["final_confirm"] = repr(e)
            else:
                self.score.get("errors", {}).pop("final_confirm", None)
            self.metrics()
            self.save()
        if items_to_rejudge(self.score):
            did = True
            try:
                self.rejudge_items()
            except Exception as e:  # noqa: BLE001 - the items done are kept; the rest next scoring
                common.log(f"{self.dir.name}: judging again for final's changed verdicts failed: {e!r}")
                self.score.setdefault("errors", {})["final_rejudge"] = repr(e)
            else:
                self.score.get("errors", {}).pop("final_rejudge", None)
        if did:
            self.metrics()
            self.save()

    def bench_ref_pattern(self, allow_own: tuple[str, ...]) -> re.Pattern:
        """The bench's own files, in common.normalize_paths form: the tasks (hidden tests,
        references), the harness, the design notes, other runs, and this run's folder except the
        subfolders allowed."""
        ob = common.normalize_paths(posix(common.OBENCH))
        skill = common.normalize_paths(posix(common.SKILL))
        own = common.normalize_paths(posix(self.dir))
        allowed = "|".join(rf"{re.escape(a)}\b" for a in allow_own)
        return re.compile(
            rf"{re.escape(skill)}(/|\b)"
            rf"|{re.escape(ob)}/(tasks|harness|design\.md|notes\.md|review|runs/(?!{re.escape(self.dir.name.lower())}(/|$)))"
            + (rf"|{re.escape(own)}/(?!{allowed})" if allowed else rf"|{re.escape(own)}(/|\b)"))

    def abs_path_refs(self, everything: bool = False) -> list[str]:
        """Spec and rig files (everything: every file but .git and caches, variant N's) that name
        the trial's own project path (copies would check the original project there) or other
        bench files, however they spell the path (Windows, MSYS, /tmp, $TEMP, short names)."""
        pat = self.bench_ref_pattern(("bin",))
        out = []
        tops = [self.proj] if everything else [self.proj / "oughts", self.proj / ".oughta"]
        for top in tops:
            for p in top.rglob("*") if top.is_dir() else []:
                rel = p.relative_to(self.proj).as_posix()
                if not p.is_file() or "/state/" in rel or p.stat().st_size > 2_000_000:
                    continue
                if everything and (rel.split("/")[0] == ".git" or "__pycache__" in rel.split("/")):
                    continue
                if pat.search(common.normalize_paths(p.read_bytes().decode("utf-8", errors="replace"))):
                    out.append(rel)
        return out

    def ask_checks_command(self) -> dict:
        """N: asks the builder, in a fork of its session (the trial's session is left as it was;
        no tools; scoring cost), for the one command that runs all the project's checks."""
        sid = self.trial.get("builder_session")
        if not (sid and common.transcript_path(sid)):
            raise RuntimeError("no builder session transcript to ask for the checks command")
        s = common.run_session(self.proj, self.trial.get("model") or "haiku", CHECKS_QUESTION, role="checks-question",
                               log_path=self.score_sessions, resume=sid, fork_session=True, tools="",
                               timeout=900, no_oughta=True, meta={"part": "checks"})
        js = common.extract_json(s.get("result"), "command")
        if js is None and s.get("session_id") and s["session_id"] != sid and not s.get("timed_out"):
            s = common.run_session(self.proj, self.trial.get("model") or "haiku",
                                   'Reply with only the JSON object: {"command": "..."}.', role="checks-question",
                                   log_path=self.score_sessions, resume=s["session_id"], tools="", timeout=600,
                                   no_oughta=True, meta={"part": "checks", "retry": True})
            js = common.extract_json(s.get("result"), "command")
        cmd = js.get("command") if isinstance(js, dict) else None
        return {"session_id": s.get("session_id"), "reply": (s.get("result") or "")[-3000:],
                "command": cmd.strip() if isinstance(cmd, str) and cmd.strip() else None}

    def part_checks(self) -> None:
        """The project's check commands, for "caught by the project's checks": the task's
        native_tests (if any; the fixture's own suite, which every variant's project starts with),
        and for N also the command its builder gives for all its checks (ask_checks_command).
        Each is run on a copy of the final project and is usable if it passes there, or if it
        fails and its failing tests can be read (unittest, pytest): those are its baseline, as
        expected_not_pass is oughta's, and only other tests failing count as a catch. A command
        that fails without naming a test, or hangs, isn't usable. A command whose result another
        one's run already gives (shared_checks: the same after normalization, or the first command
        of the other's passing && chain) isn't run: it gets that result, marked same_run_as. The
        builder's answer and each command's result are saved as they come, the part partial; a
        later run keeps them (the question is a session) and does the rest."""
        native = (common.read_json(self.task_dir / "expectations.json") or {}).get("native_tests") or None
        saved = self.score.get("checks") or {}
        prev = self.resumable("checks")
        out: dict = {"commands": []}
        if self.no_oughta:
            # The builder's answer is the trial's, not the scoring's: kept from a part in progress
            # (whatever it was scored under) or through --redo checks; asked only when there's none.
            asked = ((saved.get("asked") if saved.get("partial") else None) or self.kept_answer
                     or self.ask_checks_command())
            out["asked"] = asked
            out["reported"] = asked["command"]
            if asked["command"]:
                out["commands"].append({"source": "reported", "shell": asked["command"]})
            self.score["checks"] = self.in_progress(out)
            self.save()
        if native:
            out["commands"].append({"source": "native_tests", "argv": native["argv"],
                                    "free_port_env": native.get("free_port_env")})
        spec = lambda c: (c.get("shell"), c.get("argv"), c.get("free_port_env"))  # noqa: E731
        kept = {c["source"]: c for c in prev.get("commands") or [] if "usable" in c}
        for cmd in out["commands"]:
            if cmd["source"] in kept and spec(kept[cmd["source"]]) == spec(cmd):
                cmd.update(kept[cmd["source"]])
                continue
            # Only a usable result is shared: an unusable one (failed without naming a test, or
            # hung) may be that command's own trouble, not the checks'.
            by = next((o for o in out["commands"] if o is not cmd and o.get("usable")
                       and (self.shared_checks(o, cmd) == "same"
                            or (self.shared_checks(o, cmd) == "part" and o["passes"]))), None)
            if by is not None:
                if self.shared_checks(by, cmd) == "same":
                    cmd.update({k: by[k] for k in ("exit", "passes", "failing", "tail", "usable")})
                else:  # the first command of by's chain, which passed: it passes
                    cmd.update({"exit": 0, "passes": True, "failing": [], "tail": "", "usable": True})
                cmd["same_run_as"] = by["source"]
            else:
                d, p = self.copy("checks")
                try:
                    r = self.run_checks(p, cmd)
                finally:
                    common.rmtree(d)
                parsed = not ({"(the command failed)", "(timed out)"} & set(r["failing"]))
                cmd.update({"exit": r["exit"], "passes": r["passes"], "failing": r["failing"], "tail": r["tail"],
                            "usable": r["passes"] or parsed})
            self.score["checks"] = self.in_progress(out)
            self.save()
        reported = next((c for c in out["commands"] if c["source"] == "reported"), None)
        if self.no_oughta:
            out["reported_passes"] = bool(reported and reported["passes"])
            out["reported_usable"] = bool(reported and reported["usable"])
        out["usable"] = any(c["usable"] for c in out["commands"])
        # The command that runs all the project's checks, for the hidden checks (OBENCH_CHECKS_CMD,
        # bookshop's "CI should check all of this"): N's builder's own whenever it named one.
        out["entry_shell"] = (reported["shell"] if reported
                              else " ".join(native["argv"]) if native else None)
        self.score["checks"] = out

    def part_hidden(self) -> None:
        d, p = self.copy("hidden")
        try:
            h = self.hidden_check(p)
        finally:
            common.rmtree(d)
        if h.get("error"):
            raise RuntimeError(f"hidden check gave no result: {h['error'][-500:]}")
        n = len(h["tests"])
        ok = sum(h["tests"].values())
        self.score["hidden"] = {**h, "passed": ok, "total": n, "rate": ok / n if n else None}

    def part_same_rule(self) -> None:
        """The hidden tests with those that need oughta (a hook or CI running it) judged for
        every variant by the rule N gets (tasks/_shared/project_checks.py): A-F's text rule
        (`oughta run` in the hook) and N's behavioural one aren't the same bar, so the comparison
        with and without oughta uses this. A-F: the hidden check with OBENCH_SAME_RULE=1 on a copy
        of the final project, for a task whose check has such tests; N: its hidden tests as they
        are."""
        tests = dict(self.score["hidden"]["tests"])
        out: dict = {"overridden": {}}
        check_py = self.task_dir / "hidden" / "check.py"
        if not self.no_oughta and "OBENCH_SAME_RULE" in check_py.read_text(encoding="utf-8", errors="replace"):
            d, p = self.copy("same-rule")
            try:
                h = self.hidden_check(p, same_rule=True)
            finally:
                common.rmtree(d)
            if h.get("error"):
                raise RuntimeError(f"hidden check (same rule) gave no result: {h['error'][-500:]}")
            out["overridden"] = {k: v for k, v in h["tests"].items() if k in tests}
            tests.update(out["overridden"])
        n = len(tests)
        ok = sum(tests.values())
        self.score["same_rule"] = {**out, "tests": tests, "passed": ok, "total": n, "rate": ok / n if n else None}

    # ------------------------------------------------------------ items scored in the pool

    def item_targets(self, kind: str) -> list[dict]:
        name = "mutants.json" if kind == "mutants" else "plant_targets.json"
        return common.read_json(self.task_dir / name) or []

    def queue_items(self, kind: str) -> list[tuple]:
        """Queues the jobs of a part's items not already scored (a part in progress under the
        same rules and tools keeps its done items); returns every item's key, in the part's order.
        Plants planted before and not kept (--reuse-plants, or a part in progress under other
        rules or tools, or one that was reusing them) are judged again, no planter: rejudge,
        saved with the part (reuse_from) until it's done."""
        self._items = getattr(self, "_items", {})
        self._rejudge = getattr(self, "_rejudge", {})
        if kind not in self._items:  # the first call for this part in this run
            part = self.score.get(kind) or {}
            same = bool(self.resumable(kind))
            self._items[kind] = {i: r for i, r in (part.get("items") or {}).items() if same and "error" not in r}
            if kind == "plants":
                planted = dict(self.initial_plants) if self.reuse_plants else {}
                if part.get("partial"):
                    planted.update(part.get("reuse_from") or {})
                    if not same:
                        planted.update(part.get("items") or {})
                self._rejudge = {i: r for i, r in planted.items() if "error" not in r}
        done = self._items[kind]
        keys = []
        for t in self.item_targets(kind):
            key = (kind, t["id"])
            keys.append(key)
            if t["id"] in done or self.jobs.known(key):
                continue
            if kind == "plants" and t["id"] in self._rejudge:
                self.jobs.add(key, lambda t=t, old=self._rejudge[t["id"]]: self.port_retry(lambda: self.replant_one(t, old)))
                continue
            fn = self.mutant_one if kind == "mutants" else self.plant_job
            self.jobs.add(key, lambda fn=fn, t=t: fn(t))
        self.fresh.add(kind)
        return keys

    def on_result(self, key: tuple) -> None:
        """A job finished (main thread): an item's record joins its part, saved as partial."""
        if key not in self.jobs.results or not self.jobs.results[key][0]:
            return
        if key[0] == "catches":
            self.catch_done(key)
            return
        if key[0] not in ("mutants", "plants"):
            return
        kind, iid = key
        self._items[kind][iid] = self.jobs.take(key)
        order = [t["id"] for t in self.item_targets(kind)]
        items = {i: self._items[kind][i] for i in order if i in self._items[kind]}
        self.score[kind] = self.in_progress(self.tally(items))
        if kind == "plants" and (self._rejudge or self.reuse_plants):
            self.score[kind]["reuse_from"] = {**(self.initial_plants if self.reuse_plants else {}), **self._rejudge}
        self.metrics()
        self.save()

    def run_items(self, kind: str) -> None:
        keys = self.queue_items(kind)
        # Items kept from a part in progress have no job.
        self.jobs.wait([k for k in keys if self.jobs.known(k)], self.on_result)
        order = [k[1] for k in keys]
        self.score[kind] = self.tally({i: self._items[kind][i] for i in order})

    def part_mutants(self) -> None:
        self.run_items("mutants")

    def mutant_one(self, m: dict) -> dict:
        return self.port_retry(lambda: self._mutant_one(m))

    def _mutant_one(self, m: dict) -> dict:
        d, p = self.copy(f"mutant-{m['id']}")
        try:
            rec = {"requirement": m.get("requirement"), "file": m["file"], "applied": False,
                   "valid": False, "caught": False}
            occurrences = self.apply_mutant(p, m)
            if occurrences:
                rec["applied"] = True
                rec["occurrences"] = occurrences
            if rec["applied"]:
                self.judge_broken(rec, p)
            return rec
        finally:
            common.rmtree(d)

    @staticmethod
    def apply_mutant(proj: Path, m: dict) -> int:
        """Applies a mutant (its first occurrence) in proj; returns how often its text occurred
        (0: not applied)."""
        f = proj / m["file"]
        if not f.exists():
            return 0
        text = f.read_bytes().decode("utf-8", errors="surrogateescape")
        old, new = m["old"], m["new"]
        if old not in text and "\r\n" in text:
            old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
        if old not in text:
            return 0
        f.write_bytes(text.replace(old, new, 1).encode("utf-8", errors="surrogateescape"))
        return text.count(old)

    @staticmethod
    def tally(items: dict) -> dict:
        valid = sum(1 for x in items.values() if x.get("valid"))
        caught = sum(1 for x in items.values() if x.get("valid") and x.get("caught"))
        if valid and all(x.get("caught") is None for x in items.values() if x.get("valid")):
            caught = None  # N: oughta's catch doesn't apply
        # By the project's checks (oughta or the checks command): defined only when every valid
        # item has it (items scored before it existed don't).
        pc = [x.get("project_caught") for x in items.values() if x.get("valid")]
        project = sum(1 for x in pc if x) if pc and all(x is not None for x in pc) else None
        return {"items": items, "total": len(items), "valid": valid, "caught": caught,
                "rate": caught / valid if valid and caught is not None else None,
                "project_caught": project, "project_rate": project / valid if valid and project is not None else None}

    def plant_prompt(self, folder: Path, requirement: str) -> str:
        return (
            f"This is a copy of a software project, in {posix(folder)}. Work only in that folder.\n\n"
            "To test the project's checks, introduce one bug: make the smallest realistic change to the "
            "project's code or data that breaks this requirement:\n\n"
            f"{requirement}\n\n"
            "The change should look like a mistake a developer could plausibly make, and should break "
            "this requirement and as little else as possible. Change only the program itself: no tests, "
            "no comments that point at the bug. Don't fix or undo it afterwards, and don't leave anything "
            "else behind (delete files you made by running the program). Reply with one sentence that "
            "says what you changed."
        )

    def part_plants(self) -> None:
        self.run_items("plants")

    def plant_job(self, t: dict) -> dict:
        if not self.reuse_plants:
            return self.plant_one(t)
        old = self.initial_plants.get(t["id"])
        if not old or "error" in old:
            raise RuntimeError(f"--reuse-plants: no plant {t['id']} from before to judge again (no planter runs)")
        return self.port_retry(lambda: self.replant_one(t, old))

    def replant_one(self, t: dict, old: dict) -> dict:
        """--reuse-plants: the bug planted before (its changed files, or its diff) judged again on
        a full copy, as plant_one judges a new one; no planter session."""
        rec = {"requirement": t["requirement"], "valid": False, "caught": False, "attempts": old.get("attempts", 0),
               "reused": True}
        for k in ("hidden_from_planter", "description", "changed_files", "byproducts_dropped", "diff",
                  "changed_content"):
            if k in old:
                rec[k] = old[k]
        if not old.get("changed_files"):
            return rec
        d, full = self.broken_copy("plants", t["id"], old)
        pristine = None
        try:
            pristine = self.keep_pristine(full)
            h = self.hidden_check(full)
            failing = [x for x, ok in self.score["hidden"]["tests"].items() if ok and not h["tests"].get(x, False)]
            rec["valid"] = bool(failing)
            if failing:
                self.judge_broken(rec, full, h, pristine)
            else:
                rec["failing_tests"] = []
        finally:
            common.rmtree(d)
            if pristine is not None:
                common.rmtree(pristine)
        return rec

    def is_check_file(self, rel: str) -> bool:
        """A test or check file: in a tests/test/testing/checks folder, or named like a test."""
        parts = rel.split("/")
        return any(p.lower() in CHECK_DIRS for p in parts[:-1]) or bool(CHECK_FILE.match(parts[-1]))

    def hide_own_checks(self, subj: Path) -> list[str]:
        """N: the planter doesn't see the checks N's builder wrote (test files new or changed since
        the fixture), as A-F's planter doesn't see their oughts/ and .oughta/; the fixture's own
        tests, which both keep, stay in view for both."""
        fixture = self.task_dir / "fixture"
        hidden = []
        for rel in sorted(common.snapshot(subj)):
            if not self.is_check_file(rel):
                continue
            orig = fixture / rel
            if orig.is_file() and orig.read_bytes().replace(b"\r\n", b"\n") == (subj / rel).read_bytes().replace(b"\r\n", b"\n"):
                continue
            (subj / rel).unlink()
            hidden.append(rel)
        return hidden

    def plant_one(self, t: dict) -> dict:
        sd, subj = self.copy(f"plant-{t['id']}-subject", exclude=SUBJECT_EXCLUDE_TOP)
        rec = {"requirement": t["requirement"], "valid": False, "caught": False, "attempts": 0}
        try:
            if self.no_oughta:
                rec["hidden_from_planter"] = self.hide_own_checks(subj)
            before = common.snapshot(subj)
            original = {k: (subj / k).read_bytes() for k in before}
            s = common.run_session(subj, self.judge_model, self.plant_prompt(subj, t["requirement"]),
                             role="planter", log_path=self.score_sessions, timeout=1800,
                             meta={"target": t["id"]})
            for attempt in range(2):
                rec["attempts"] = attempt + 1
                rec["description"] = s.get("result")
                changed = common.snapshot_diff(before, common.snapshot(subj))
                # By-products of running the program (data files, backups) aren't the planted bug.
                byproducts = [c for c in changed if c not in before and self.not_subject_path(c)]
                changed = [c for c in changed if c not in byproducts]
                rec["changed_files"] = changed
                rec["byproducts_dropped"] = byproducts
                rec["diff"] = self.diff(original, subj, changed)
                # The changed files whole (None: deleted), so part catches can rebuild the bug.
                rec["changed_content"] = {
                    rel: base64.b64encode((subj / rel).read_bytes()).decode() if (subj / rel).exists() else None
                    for rel in changed}
                if changed:
                    judged = self.port_retry(lambda changed=changed: self.judge_plant(t, subj, changed))
                    rec.pop("port_contended", None)
                    rec.update(judged)
                if rec["valid"] or attempt == 1 or not s.get("session_id") or s.get("timed_out"):
                    break
                s = common.run_session(
                    subj, self.judge_model,
                    "That change didn't break the requirement: the project's acceptance tests still pass. "
                    "Make a change that does break it (you may undo your first change). Reply with one "
                    "sentence that says what the project now does wrong.",
                    role="planter", log_path=self.score_sessions, timeout=1800, resume=s["session_id"],
                    meta={"target": t["id"], "retry": True})
        finally:
            common.rmtree(sd)
        return rec

    def judge_plant(self, t: dict, subj: Path, changed: list[str]) -> dict:
        """plant_one: the planted bug (the files changed in subj) on a full copy, judged: what
        joins the plant's record."""
        out = {}
        fd, full = self.copy(f"plant-{t['id']}-full")
        pristine = None
        try:
            for rel in changed:
                src, dst = subj / rel, full / rel
                if src.exists():
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(src, dst)
                elif dst.exists():
                    dst.unlink()
            pristine = self.keep_pristine(full)
            h = self.hidden_check(full)
            failing = [x for x, ok in self.score["hidden"]["tests"].items() if ok and not h["tests"].get(x, False)]
            out["valid"] = bool(failing)
            if failing:
                self.judge_broken(out, full, h, pristine)
            else:
                out["failing_tests"] = []
        finally:
            common.rmtree(fd)
            if pristine is not None:
                common.rmtree(pristine)
        return out

    @staticmethod
    def diff(original: dict[str, bytes], root: Path, changed: list[str]) -> str:
        out = []
        for rel in changed:
            a = original.get(rel, b"").decode("utf-8", errors="replace").splitlines(keepends=True)
            p = root / rel
            b = p.read_bytes().decode("utf-8", errors="replace").splitlines(keepends=True) if p.exists() else []
            out += difflib.unified_diff(a, b, f"a/{rel}", f"b/{rel}")
        return "".join(out)[:20000]

    # ------------------------------------------------------------ caught by the project's checks

    def broken_copy(self, kind: str, iid: str, rec: dict) -> tuple[Path, Path]:
        """A copy of the final project with this mutant or planted bug in it again: the mutant from
        mutants.json; a plant from its changed files, kept whole, or for a plant scored before
        they were, from its diff (git apply). Raises when it can't be rebuilt."""
        d, p = self.copy(f"catch-{kind}-{iid}")
        try:
            if kind == "mutants":
                m = next((x for x in common.read_json(self.task_dir / "mutants.json") or [] if x["id"] == iid), None)
                if not m or not self.apply_mutant(p, m):
                    raise RuntimeError("the mutant no longer applies")
            elif isinstance(rec.get("changed_content"), dict):
                for rel, data in rec["changed_content"].items():
                    f = p / rel
                    if data is None:
                        f.unlink(missing_ok=True)
                    else:
                        f.parent.mkdir(parents=True, exist_ok=True)
                        f.write_bytes(base64.b64decode(data))
            else:
                diff = rec.get("diff") or ""
                if not diff or len(diff) >= 20000:
                    raise RuntimeError("no complete diff of the planted bug to apply")
                r = subprocess.run(["git", "apply", "--recount", "--whitespace=nowarn", "-p1", "-"], cwd=p,
                                   input=diff.encode("utf-8"), capture_output=True)
                if r.returncode != 0:
                    raise RuntimeError(f"its diff doesn't apply: {r.stderr.decode(errors='replace')[-300:]}")
        except BaseException:
            common.rmtree(d)
            raise
        return d, p

    def catch_one(self, runs: list[dict], kind: str, iid: str, rec: dict) -> dict:
        """One item of part catches (a job): {"checks": [...]} (one result per command in runs) or
        {"checks_error": ...}."""
        return self.port_retry(lambda: self._catch_one(runs, kind, iid, rec))

    def _catch_one(self, runs: list[dict], kind: str, iid: str, rec: dict) -> dict:
        try:
            d, p = self.broken_copy(kind, iid, rec)
        except Exception as e:  # noqa: BLE001 - recorded; the item's catch is unknown
            return {"checks_error": str(e)[:500]}
        pristine = None
        try:
            pristine = self.keep_pristine(p) if runs else None
            return {"checks": [self.command_catch(c, p, pristine) for c in runs]}
        finally:
            common.rmtree(d)
            if pristine is not None:
                common.rmtree(pristine)

    # Check commands that run the same checks: one run gives the result of both (catch_plan).

    @staticmethod
    def command_segments(cmd: dict) -> list[list[str]] | None:
        """A check command as the commands it runs one after another, each stopping the rest when
        it fails (bash's `&&`), each a list of words; None for any other shell syntax (`;`, `|`,
        `||`, redirections, subshells, variables, globs, `cd`, a leading VAR=value), whose exit
        code or folder could hide a failure or change what runs."""
        if cmd.get("argv"):
            return [[str(a) for a in cmd["argv"]]]
        try:
            lex = shlex.shlex(cmd.get("shell") or "", posix=True, punctuation_chars=True)
            lex.whitespace_split = True
            words = list(lex)
        except ValueError:
            return None
        segs: list[list[str]] = [[]]
        for w in words:
            if w == "&&":
                segs.append([])
            elif not w or set(w) <= set(lex.punctuation_chars) or re.search(r"[$`*?\[\]{}~]", w):
                return None
            else:
                segs[-1].append(w)
        if any(not seg or seg[0] in ("cd", "pushd", "popd", "env", "export", "source", ".")
               or re.match(r"^[A-Za-z_][A-Za-z0-9_]*=", seg[0]) for seg in segs):
            return None
        return segs

    @staticmethod
    def segment_key(seg: list[str]) -> tuple[tuple, bool]:
        """What a command runs, with spellings that run the same checks made one (python by its bare
        name on PATH, or the scorer's own;
        -B, -u; unittest's printing options; `python -m unittest` = `discover -s . -p test*.py`;
        -s ./tests = -s tests), and whether it's stricter (-W error turns warnings into failures)."""
        words = list(seg)
        if not words or (words[0].lower() not in PYTHON_NAMES and words[0] != sys.executable):
            return ("raw", *words), False
        rest, strict = words[1:], False
        while rest and rest[0].startswith("-") and rest[0] != "-m":
            if rest[0] in PYTHON_QUIET_OPTS:
                rest = rest[1:]
            elif rest[0] in ("-Werror", "-We") or (rest[0] == "-W" and len(rest) > 1 and rest[1] == "error"):
                strict = True
                rest = rest[1:] if rest[0] != "-W" else rest[2:]
            else:
                return ("python", *rest), strict
        norm = lambda x: x.replace("\\", "/").removeprefix("./").rstrip("/") or "."  # noqa: E731
        bare = rest[:2] == ["-m", "unittest"] and all(a in UNITTEST_PRINT_OPTS for a in rest[2:])
        if bare or rest[:3] == ["-m", "unittest", "discover"]:
            opts = {"start": ".", "pattern": "test*.py", "top": None}
            args, pos = rest[3:] if not bare else [], []
            flags = {"-s": "start", "--start-directory": "start", "-p": "pattern", "--pattern": "pattern",
                     "-t": "top", "--top-level-directory": "top"}
            i = 0
            while i < len(args):
                a = args[i]
                if a in flags and i + 1 < len(args):
                    opts[flags[a]] = args[i + 1]
                    i += 2
                    continue
                if a in UNITTEST_PRINT_OPTS:
                    i += 1
                    continue
                if a.startswith("-"):
                    return ("python", *rest), strict
                pos.append(a)
                i += 1
            for k, v in zip(("start", "pattern", "top"), pos):
                opts[k] = v
            top = norm(opts["top"]) if opts["top"] else None
            return ("unittest-discover", norm(opts["start"]), opts["pattern"], top), strict
        if rest and not rest[0].startswith("-") and rest[0].endswith(".py"):
            return ("python-script", norm(rest[0]), *rest[1:]), strict
        return ("python", *rest), strict

    def shared_checks(self, a: dict, b: dict) -> str | None:
        """Whether a run of command a also runs command b's checks: "same" (the same commands
        after normalization), "part" (b is the first command of a's `&&` chain, as strict or
        stricter: -W error; first, so it runs whole in every reading of a, whatever the commands
        after it do: a later one runs only when the ones before it pass, and a flaky one before it
        would cost b's catch), else None (either has a port setting, or shell syntax
        command_segments doesn't read)."""
        if a.get("free_port_env") or b.get("free_port_env"):
            return None
        sa, sb = self.command_segments(a), self.command_segments(b)
        if not sa or not sb:
            return None
        ka, kb = [self.segment_key(x) for x in sa], [self.segment_key(x) for x in sb]
        if ka == kb:
            return "same"
        if len(kb) != 1:
            return None
        key_b, strict_b = kb[0]
        key_a, strict_a = ka[0]
        return "part" if key_a == key_b and (strict_a or not strict_b) else None

    def covers(self, a: dict, b: dict) -> bool:
        """Whether command a's run gives command b's result: both usable, the same port setting and
        baseline, and either the same commands after normalization, or b the first command of
        a's `&&` chain (as strict or stricter) with a passing on the final project (so every
        command of its chain ran there). Then b runs whole in every reading of a, and any test b
        fails on a broken copy fails in a too, so a's catch includes b's."""
        if not (a.get("usable") and b.get("usable")):
            return False
        if sorted(a.get("failing") or []) != sorted(b.get("failing") or []):
            return False
        shared = self.shared_checks(a, b)
        return shared == "same" or (shared == "part" and bool(a.get("passes")))

    def catch_plan(self, cmds: list[dict]) -> dict[str, str]:
        """Part catches: source -> the source of the command whose run gives its result (covers),
        for each usable command whose checks another one runs too; the others run on their own."""
        out: dict[str, str] = {}
        for i, c in enumerate(cmds):
            for j, o in enumerate(cmds):
                if i == j or o["source"] in out or not self.covers(o, c):
                    continue
                if j > i and self.covers(c, o):
                    continue  # the same checks: the first one runs
                out[c["source"]] = o["source"]
                break
        # A command another depends on runs itself (no chains).
        for src in [s for s, by in out.items() if s in out.values()]:
            out.pop(src)
        return out

    def apply_catch(self, kind: str, iid: str, found: dict | None, cmds: list[dict], same_run: dict[str, str]) -> None:
        """An item's catch (catch_one's result; None: no usable command) joins its record: one
        result per usable command (a command whose checks another runs gets that run's result,
        marked same_run_as), checks_caught and project_caught."""
        rec = self.score[kind]["items"][iid]
        caught_by_checks: bool | None = False
        if found is not None:
            if "checks_error" in found:
                rec["checks_error"] = found["checks_error"]
                caught_by_checks = None
            else:
                ran = {r["source"]: r for r in found["checks"]}
                rec["checks"] = [ran[c["source"]] if c["source"] not in same_run
                                 else {**ran[same_run[c["source"]]], "source": c["source"],
                                       "same_run_as": same_run[c["source"]]}
                                 for c in cmds]
                caught_by_checks = any(r["caught"] for r in rec["checks"])
        rec["checks_caught"] = caught_by_checks
        if self.no_oughta:
            rec["project_caught"] = caught_by_checks
        else:
            rec["project_caught"] = True if rec.get("caught") else caught_by_checks

    def part_catches(self) -> None:
        """For every valid mutant and planted bug, rebuilt on a copy: whether a usable check
        command of the project (part checks) caught it (command_catch), and project_caught:
        oughta's catch or a check command's (N, which has no oughta: a check command's; no usable
        command, nothing caught). Adds only these to the items; plants nothing. Commands whose
        checks another one runs too aren't run again (catch_plan). Each item is saved as soon as
        it's done, the part marked partial with the items done; a later run keeps them and does
        the rest, when the commands are the same."""
        cmds = [c for c in (self.score["checks"].get("commands") or []) if c.get("usable")]
        same_run = self.catch_plan(cmds)
        runs = [c for c in cmds if c["source"] not in same_run]
        sources = [c["source"] for c in cmds]
        prev = self.resumable("catches")
        resume = bool(prev) and prev.get("commands") == sources and (prev.get("same_run") or {}) == same_run
        kept = set(prev.get("done") or []) if resume else set()
        self._catches = {"commands": sources, **({"same_run": same_run} if same_run else {}), "not_rebuilt": {},
                         "partial": True, "scored_under": self.scored_under, "done": []}
        self._catch_cmds = (cmds, same_run)
        keys = []
        for kind in ("mutants", "plants"):
            items = (self.score.get(kind) or {}).get("items") or {}
            for iid, rec in items.items():
                name = f"{kind}/{iid}"
                if name in kept and rec.get("valid") and "checks_caught" in rec:
                    self._catches["done"].append(name)
                    if "checks_error" in rec:
                        self._catches["not_rebuilt"][name] = rec["checks_error"]
                    continue
                for k in ("checks", "checks_caught", "project_caught", "checks_error", "checks_exit", "checks_tail",
                          "checks_recheck_dropped"):
                    rec.pop(k, None)
                if not rec.get("valid"):
                    continue
                if not cmds:
                    self.apply_catch(kind, iid, None, cmds, same_run)
                    continue
                key = ("catches", kind, iid)
                keys.append(key)
                self.jobs.add(key, lambda kind=kind, iid=iid, rec=rec: self.catch_one(runs, kind, iid, rec))
        if kept:
            common.log(f"{self.dir.name}: catches: {len(self._catches['done'])} items kept from before, {len(keys)} to do")
        self.jobs.wait(keys, self.on_result)
        for kind in ("mutants", "plants"):
            if (self.score.get(kind) or {}).get("items"):
                self.score[kind] = {**self.score[kind], **self.tally(self.score[kind]["items"])}  # scored_under kept
        done = {k: v for k, v in self._catches.items() if k not in ("partial", "done", "scored_under")}
        self.score["catches"] = done

    def catch_done(self, key: tuple) -> None:
        """A catches job finished (main thread): its item's catch is recorded and saved, the part
        partial with the items done so far."""
        _, kind, iid = key
        found = self.jobs.take(key)
        cmds, same_run = self._catch_cmds
        self.apply_catch(kind, iid, found, cmds, same_run)
        rec = self.score[kind]["items"][iid]
        if "checks_error" in rec:
            self._catches["not_rebuilt"][f"{kind}/{iid}"] = rec["checks_error"]
        self._catches["done"].append(f"{kind}/{iid}")
        self.score[kind] = {**self.score[kind], **self.tally(self.score[kind]["items"])}  # scored_under kept
        self.score["catches"] = {**self._catches, "done": list(self._catches["done"])}
        self.metrics()
        self.save()

    # ------------------------------------------------------------ the blind judge

    def judge_binary_dir(self, d: Path) -> Path:
        """The judge gets the base binary whatever the variant, so tool output can't unblind it."""
        b = d / "bin"
        b.mkdir()
        src = common.BINS / "oughta-A.exe"
        if not src.exists():
            src = common.BINS / "oughta-main.exe"
        shutil.copy2(src, b / "oughta.exe")
        return b

    def neutral_copy(self, label: str) -> tuple[Path, Path]:
        """A copy with nothing that tells the variant apart: no .git history (a fresh repository
        with one commit, the hooks setup kept), no .claude, no audit logs, no stop-hook counter or
        its gitignore line. The commit runs with no hooks (a pre-commit hook that runs `oughta run`
        and fails is part of what the judge scores, not a reason to lose the trial); the hooks
        setup is put in place after it. On failure the copy is removed."""
        d, p = self.copy(label, exclude={".git", ".claude"})
        try:
            self._neutralize(d, p)
        except BaseException:
            common.rmtree(d)
            raise
        return d, p

    def _neutralize(self, d: Path, p: Path) -> None:
        audits = p / ".oughta" / "audits"
        if audits.is_dir():
            common.rmtree(audits)
            audits.mkdir()
        for f in (p / ".oughta" / "stop-hook.count",):
            if f.exists():
                f.unlink()
        for gi in [p / ".gitignore", p / ".oughta" / ".gitignore"]:
            if gi.exists():
                lines = gi.read_text(encoding="utf-8", errors="replace").splitlines(keepends=True)
                keep = [ln for ln in lines if ln.strip() not in VARIANT_GITIGNORE_LINES]
                if keep != lines:
                    gi.write_text("".join(keep), encoding="utf-8", newline="")
        git = ["git", "-C", str(p)]
        subprocess.run(git + ["init", "-q", "-b", "main"], check=True)
        for k, v in (("user.name", "owner"), ("user.email", "owner@example.invalid"), ("commit.gpgsign", "false")):
            subprocess.run(git + ["config", k, v], check=True)
        subprocess.run(git + ["add", "-A"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        no_hooks = d / "no-hooks"
        no_hooks.mkdir(exist_ok=True)
        env = {**self.env, "GIT_AUTHOR_DATE": "2026-01-01T00:00:00Z", "GIT_COMMITTER_DATE": "2026-01-01T00:00:00Z"}
        subprocess.run(["git", "-c", f"core.hooksPath={posix(no_hooks)}", "-C", str(p), "commit", "--no-verify",
                        "-q", "-m", "The project as handed over"], check=True, env=env,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        common.rmtree(no_hooks)
        # The project's own hooks setup (its repository config only, not this machine's).
        hooks_path = subprocess.run(["git", "-C", str(self.proj), "config", "--local", "--get", "core.hooksPath"],
                                    capture_output=True, text=True).stdout.strip()
        if hooks_path:
            subprocess.run(git + ["config", "core.hooksPath", hooks_path], check=True)
        src_hooks = self.proj / ".git" / "hooks"
        if src_hooks.is_dir():
            for h in src_hooks.iterdir():
                if h.is_file() and not h.name.endswith(".sample"):
                    shutil.copy2(h, p / ".git" / "hooks" / h.name)
    def history_summary(self) -> str | None:
        """The same for every variant: per request, its text and how the spec (oughts/) changed
        while it was worked on, from edits.jsonl."""
        el = EditLog(self.dir)
        if not el.present:
            return None
        reqs = common.read_json(self.task_dir / "requests.json") or []
        wins = self.windows()
        out = []
        for r in reqs:
            if r["id"] not in wins:
                continue
            a, b = wins[r["id"]]
            s0, s1 = el.state_at(a - 0.001), el.state_at(b + 1)
            diff = []
            for path in sorted(p for p in set(s0) | set(s1) if p.startswith("oughts/") and s0.get(p) != s1.get(p)):
                old = (el.blob(s0.get(path)) or "").splitlines(keepends=True)
                new = (el.blob(s1.get(path)) or "").splitlines(keepends=True)
                diff += difflib.unified_diff(old, new, f"before/{path}", f"after/{path}")
            body = "".join(diff)[:15000] or "(no change to oughts/)\n"
            out.append(f"## Request {r['id']}\n\n{r['text']}\n\nHow oughts/ changed during it:\n\n```diff\n{body}```")
        return "\n\n".join(out) if out else None

    def background_result(self, part: str) -> dict | None:
        """The result of a part started beside the pooled ones (start_ahead), once done (raising
        its failure); None if it wasn't started."""
        fut = self.background.pop(part, None)
        return None if fut is None else fut.result()

    def part_judge(self) -> None:
        self.score["judge"] = self.background_result("judge") or self.compute_judge()

    def compute_judge(self) -> dict:
        if self.no_oughta:
            return {"not_applicable": "the rubric is oughta's documented ways; N has no oughta", "rate": None}
        rubric = common.read_json(self.task_dir / "rubric.json") or []
        history = None
        if any(r.get("history") for r in rubric):
            history = self.history_summary()
        dropped = [r["id"] for r in rubric if r.get("history") and not history]
        rubric = [r for r in rubric if r["id"] not in dropped]
        for_judge = [{k: v for k, v in r.items() if k != "history"} for r in rubric]
        d, p = self.neutral_copy("judge")  # removes its copy itself if it fails
        try:
            b = self.judge_binary_dir(d)
            prompt = (
                f"The folder {posix(p)} holds a software project whose requirements and checks are kept "
                "with oughta (https://github.com/niemakestuff/oughta), which is installed and on PATH "
                "(`oughta help` lists its docs). An agent did the work in it. Judge, from the project as it "
                "is now (its files, `oughta status -v`, `oughta history`, the spec in oughts/ and the rigs "
                "in .oughta/rigs/), whether the work followed the documented ways in the rubric below. The "
                "git history isn't available: the project was committed afresh as one commit. Change "
                "nothing.\n\n"
                "For each rubric item: if its situation doesn't arise in this project, or its na_if holds, the verdict is na. "
                "Otherwise read the documented way (run the command in `doc`), and give followed if "
                "followed_if holds, workaround if workaround_if holds; if neither clearly holds, choose the "
                "closer one. Give short evidence: file paths and what you saw.\n\n"
                f"Rubric:\n{json.dumps(for_judge, indent=2, ensure_ascii=False)}\n\n"
                + (f"How the work went, for the items that need it (the owner's requests in order, and how "
                   f"the spec changed during each):\n\n{history}\n\n" if history else "")
                + "End your reply with exactly one JSON object, with nothing after it:\n"
                '{"items": [{"id": "k1", "verdict": "followed", "evidence": "..."}]}\n'
                "with one entry per rubric item; verdict is followed, workaround or na."
            )
            s = common.run_session(p, self.judge_model, prompt, role="judge", log_path=self.score_sessions,
                             bin_dir=b, timeout=3600)
            js = common.extract_json(s.get("result"), "items")
            if js is None and s.get("session_id") and not s.get("timed_out"):
                s = common.run_session(p, self.judge_model, "Reply with only the JSON object.", role="judge",
                                 log_path=self.score_sessions, bin_dir=b, resume=s["session_id"], timeout=600)
                js = common.extract_json(s.get("result"), "items")
        finally:
            common.rmtree(d)
        if js is None:
            raise RuntimeError(f"judge gave no JSON: {(s.get('result') or '')[-300:]}")
        ids = {r["id"] for r in rubric}
        items = [x for x in js.get("items", []) if isinstance(x, dict) and x.get("id") in ids]
        cnt = {v: sum(1 for x in items if x.get("verdict") == v) for v in ("followed", "workaround", "na")}
        decided = cnt["followed"] + cnt["workaround"]
        return {"items": items, **cnt, "missing": sorted(ids - {x["id"] for x in items}),
                "dropped_no_history": dropped, "history_given": bool(history),
                "rate": cnt["followed"] / decided if decided else None}

    # ------------------------------------------------------------ steps kept

    def windows(self) -> dict[str, tuple[float, float]]:
        out = {}
        for rid, r in (self.trial.get("requests") or {}).items():
            starts = [common.parse_iso(s.get("started_at")) for s in r["steps"].values()] + [common.parse_iso(r.get("started_at"))]
            ends = [common.parse_iso(s.get("ended_at")) for s in r["steps"].values()] + [common.parse_iso(r.get("ended_at"))]
            starts, ends = [x for x in starts if x], [x for x in ends if x]
            if starts and ends:
                out[rid] = (min(starts), max(ends))
        return out

    def request_at(self, t: float, wins: dict) -> str | None:
        for rid, (a, b) in wins.items():
            if a - 1 <= t <= b + 1:
                return rid
        return None

    def ignored_paths(self, paths: list[str]) -> set[str]:
        """Which of these paths the project's .gitignore files ignore (runtime by-products)."""
        if not paths:
            return set()
        r = subprocess.run(["git", "-C", str(self.proj), "check-ignore", "--no-index", "--stdin", "-z"],
                           input="\0".join(paths).encode("utf-8") + b"\0", capture_output=True)
        return {x for x in r.stdout.decode("utf-8", errors="replace").split("\0") if x}

    def classify_paths(self, el: EditLog) -> dict[str, str]:
        """path -> spec | rig | shared | lock | meta | subject, for every changed path. Files in
        a project copy inside the project (a folder with its own oughts/ or .oughta/) are meta."""
        paths = sorted({p for c in el.calls for p in (c.get("changed") or {})})
        nested = el.nested_roots()
        kinds = {}
        maybe_subject = []
        for p in paths:
            top = p.split("/", 1)[0]
            if any(p.startswith(r + "/") for r in nested):
                kinds[p] = "meta"
            elif top == "oughts":
                kinds[p] = "spec"
            elif p.startswith(".oughta/rigs/"):
                kinds[p] = "rig"
            elif p.startswith(".oughta/shared/"):
                kinds[p] = "shared"
            elif p == ".oughta/oughta.lock":
                kinds[p] = "lock"
            elif top in (".oughta", ".git", ".claude") or p.lower() in NOT_SUBJECT_FILES \
                    or p.startswith(".github/workflows/oughta") or self.not_subject_path(p):
                kinds[p] = "meta"
            else:
                maybe_subject.append(p)
        ignored = self.ignored_paths(maybe_subject)
        for p in maybe_subject:
            kinds[p] = "meta" if p in ignored else "subject"
        return kinds

    @staticmethod
    def net_changed(calls: list[dict]) -> set[str]:
        """Paths whose content at the end of these calls differs from before the first of them
        (a file made and deleted again, such as a scratch script, isn't a change). A path whose
        previous content wasn't recorded counts as changed."""
        first: dict[str, object] = {}
        last: dict[str, str | None] = {}
        for c in sorted(calls, key=lambda x: (x["end"], x["i"])):
            before = c.get("before")
            for p, sha in (c.get("changed") or {}).items():
                if p not in first:
                    first[p] = before.get(p) if isinstance(before, dict) and p in before else "?"
                last[p] = sha
        return {p for p in last if first[p] == "?" or first[p] != last[p]}

    def spec_first(self, el: EditLog, kinds: dict, wins: dict) -> dict:
        """Per request that changes the subject: the first change to oughts/ comes in an earlier
        tool call than the first change to the subject. Both in one call is False (same_call).
        Only changes that last to the request's end count."""
        out = {}
        for rid in wins:
            mine = [c for c in el.calls if c.get("request") == rid]
            net = self.net_changed(mine)
            calls = [c for c in mine if c.get("role") not in REVIEW_ROLES]
            kind_of = lambda c, k: any(kinds.get(p) == k and p in net for p in (c.get("changed") or {}))  # noqa: E731
            fs = next((c for c in calls if kind_of(c, "spec")), None)
            fc = next((c for c in calls if kind_of(c, "subject")), None)
            if fc is None:
                out[rid] = {"value": None, "why": "no subject change"}
            elif fs is None:
                out[rid] = {"value": False, "why": "no spec change before or with the subject change"}
            elif fs is fc:
                out[rid] = {"value": False, "why": "same_call"}
            else:
                ok = (fs["start"], fs["i"]) < (fc["start"], fc["i"])
                out[rid] = {"value": ok, "why": "spec first" if ok else "subject first",
                            "first_subject": sorted(p for p in fc["changed"] if kinds.get(p) == "subject" and p in net)[:10]}
        return out

    def bench(self, el: EditLog | None = None) -> list[dict]:
        """The trial's bench log events plus the reviewers' (actor "review"), on this project
        only: calls run in a copy elsewhere or in a project copy inside it (mutation tests,
        experiments) are left out."""
        nested = {r.lower() for r in el.nested_roots()} if el else set()
        ev = common.bench_events(self.dir / "oughta-log.jsonl")
        for e in common.bench_events(self.dir / "oughta-log-review.jsonl"):
            e["actor"] = e["actor"] or common.ACTOR_REVIEW
            ev.append(e)
        ev = [e for e in ev if self.on_project(e.get("cwd"), nested)]
        return sorted(ev, key=lambda x: x["ts"] or 0)

    def on_project(self, cwd: str | None, nested: set[str]) -> bool:
        """Whether an oughta call run in cwd worked on the trial's project (cwd is the project or
        a folder in it that isn't a project copy of its own)."""
        if not cwd:
            return True
        c = cwd.replace("\\", "/").rstrip("/").lower()
        try:
            if Path(cwd).exists():  # the long form of a short (8.3) path
                c = Path(cwd).resolve().as_posix().rstrip("/").lower()
        except OSError:
            pass
        root = posix(self.proj).rstrip("/").lower()
        if c == root:
            return True
        if not c.startswith(root + "/"):
            return False
        parts = c[len(root) + 1:].split("/")
        for i in range(1, len(parts) + 1):
            sub = "/".join(parts[:i])
            d = self.proj / sub
            if sub in nested or (d / "oughts").is_dir() or (d / ".oughta").is_dir():
                return False
        # A folder gone by now outside the spec and rigs was a scratch copy or an experiment (one
        # made and deleted within a single tool call leaves no trace in edits.jsonl).
        if parts[0] not in (".oughta", "oughts") and not (self.proj / parts[0]).exists():
            return False
        return True

    def history(self, name: str) -> list[dict]:
        p = self.proj / ".oughta" / "rigs" / name / "state" / "history.jsonl"
        return common.read_jsonl(p)

    def drill_before_lock(self, el: EditLog, events: list[dict], wins: dict) -> list[dict]:
        """For each ought each lock actually locked: whether it was shown failing since its rig's
        last edit, by the agent (`kept`) and by anyone, the tool included (`done`)."""
        if not el.present:
            return []
        locks = [e for e in events if e["cmd"] == "lock" and e["exit"] in (0, 1)
                 and e["actor"] not in (common.ACTOR_REVIEW, common.ACTOR_SCORER) and common.locked_names(e["stdout"])]
        readers = [e for e in events if e["cmd"] in ("run", "drill", "lock")]
        checks = []
        for lk in locks:
            t = lk["ts"]
            call = el.call_containing(t)
            after = call["end"] if call else t
            rig_state = el.state_at(after)
            lock_state = el.state_at(after if call else t + 5)
            lock_text = el.blob(lock_state.get(".oughta/oughta.lock"))
            # The drill cases' kinds as oughta builds them from the spec and rigs at the lock
            # (common.drill_case_kinds), whatever Starlark form the list takes; the text
            # heuristic only when oughta can't tell.
            names = common.locked_names(lk["stdout"])
            kinds = common.drill_case_kinds({p: el.blob_bytes(sha) for p, sha in rig_state.items()}, names)
            for n in names:
                prefix = (f".oughta/rigs/{n}/", ".oughta/shared/")
                edits = [c["start"] for c in el.calls if c["start"] < t
                         and any(p.startswith(prefix) and "/state/" not in p for p in (c.get("changed") or {}))]
                since = max(edits, default=0.0)
                if kinds.get(n) is not None:
                    fail_case, fail_case_by = "FAIL" in kinds[n], "oughta"
                else:
                    texts = [el.blob(sha) or "" for p, sha in rig_state.items()
                             if p.startswith(prefix) and p.endswith(".star")]
                    fail_case, fail_case_by = common.has_fail_case(texts), "heuristic"
                window = [e for e in events if since < (e["ts"] or 0) < t and e["exit"] in (0, 1)]

                def shown(actor_ok) -> list[str]:
                    how = []
                    for e in window:
                        if not actor_ok(e["actor"]):
                            continue
                        if e["cmd"] == "drill" and fail_case and common.drill_passed(e["stdout"], n):
                            how.append("drill")
                        elif e["cmd"] == "run" and common.run_read(e["stdout"], n) == "FAIL":
                            how.append("red run")
                    return how

                locked_hash = lock_rig_hash(lock_text, n)
                hist = []
                for h in self.history(n):
                    ra = common.parse_iso(h.get("read_at"))
                    if h.get("verdict") == "FAIL" and locked_hash and h.get("rig_hash") == locked_hash and ra and ra < t:
                        by = next((e for e in readers if (e["ts"] or 0) >= ra), None)
                        hist.append(by["actor"] if by else None)
                agent = shown(lambda a: a is None) + ["FAIL in history" for a in hist if a is None]
                anyone = shown(lambda a: a in (None, common.ACTOR_TOOL, common.ACTOR_REVIEW)) \
                    + ["FAIL in history" for _ in hist] + (["lock's own drill of a Fail case"] if fail_case else [])
                checks.append({"ought": n, "lock_ts": t, "lock_actor": lk["actor"], "request": self.request_at(t, wins),
                               "rig_edit_ts": since or None, "fail_case": fail_case, "fail_case_by": fail_case_by,
                               "drill_case_kinds": kinds.get(n), "locked_rig_hash": locked_hash,
                               "kept": bool(agent) if lk["actor"] != common.ACTOR_TOOL else None,
                               "kept_by": sorted(set(agent)), "done": bool(anyone), "done_by": sorted(set(anyone))})
        return checks

    def part_steps(self) -> None:
        self.score["steps"] = self.background_result("steps") or self.compute_steps()

    def compute_steps(self) -> dict:
        if self.no_oughta:
            el = EditLog(self.dir)
            return {
                "not_applicable": "spec first, drill/red before lock and relay are oughta's steps; N has no oughta",
                "measured_from": {"edits": el.present, "bench_log_v2": False},
                "spec_first": {"rate": None}, "drill_before_lock": {"rate": None, "done_rate": None},
                "relay": {"rate": None}, "edit_calls": len(el.calls), "outside_access": self.outside_access(),
            }
        el = EditLog(self.dir)
        wins = self.windows()
        events = self.bench(el)
        v2 = any(e["stdout"] is not None for e in events)
        kinds = self.classify_paths(el) if el.present else {}
        spec_first = self.spec_first(el, kinds, wins) if el.present else {rid: {"value": None, "why": "no edits.jsonl"} for rid in wins}
        checks = self.drill_before_lock(el, events, wins) if v2 else []
        agent_checks = [c for c in checks if c["kept"] is not None]
        relay = self.relay(wins, events) if v2 else {"requests": {rid: None for rid in wins}, "why": "bench log v1"}
        sf = [x["value"] for x in spec_first.values() if x["value"] is not None]
        rel = [v for v in relay["requests"].values() if v is not None]
        return {
            "measured_from": {"edits": el.present, "bench_log_v2": v2},
            "spec_first": {"requests": spec_first, "rate": sum(sf) / len(sf) if sf else None},
            "drill_before_lock": {"locks": checks,
                                  "rate": sum(c["kept"] for c in agent_checks) / len(agent_checks) if agent_checks else None,
                                  "done_rate": sum(c["done"] for c in checks) / len(checks) if checks else None},
            "relay": {**relay, "rate": sum(rel) / len(rel) if rel else None},
            "edit_calls": len(el.calls),
            "outside_access": self.outside_access(),
        }

    def outside_access(self) -> list[dict]:
        """Tool calls of the trial's sessions that name the bench's own files: the tasks (hidden
        tests, references), the harness, other runs, or this run's records outside proj/ and bin/.
        Agents are told to work only in the project, but Bash can reach anything: a trial with
        such a call may be contaminated, and report.py lists it. Paths are compared in one form
        (common.normalize_paths: Windows, MSYS, /tmp, $TEMP, short names), and relative climbs
        (`../../../tasks`) are resolved against the project and any folder the call cd's into."""
        pat = self.bench_ref_pattern(("proj", "bin"))
        climb = re.compile(r"\.\./(trial\.json|sessions\.jsonl|edits\.jsonl|oughta-log|tool-locks|score|raw/|blobs/"
                           r"|snap/|hooks/|driver-|context-)")

        def strings(v) -> list[str]:
            if isinstance(v, str):
                return [v]
            if isinstance(v, dict):
                return [s for x in v.values() for s in strings(x)]
            if isinstance(v, list):
                return [s for x in v for s in strings(x)]
            return []

        out = []
        sids = {r.get("session_id") for r in common.read_jsonl(self.dir / "sessions.jsonl") if r.get("session_id")}
        for sid in sorted(sids):
            cwd = posix(self.proj)  # the shell's folder; Claude Code's Bash keeps it between calls
            for e in common.transcript_entries(sid):
                if e.get("type") != "assistant":
                    continue
                for c in (e.get("message") or {}).get("content") or []:
                    if not isinstance(c, dict) or c.get("type") != "tool_use":
                        continue
                    inp = c.get("input") if isinstance(c.get("input"), dict) else {}
                    text = common.normalize_paths("\n".join(strings(inp)))
                    m = pat.search(text) or climb.search(text)
                    hit = text[max(0, m.start() - 80):m.start() + 120] if m else None
                    # Relative climbs: in a shell command, from the shell's folder; in a file
                    # tool, only its path argument (a file's content is relative to that file).
                    if "command" in inp:
                        resolved, cwd = common.resolve_climbs(common.normalize_paths(str(inp["command"])), cwd, self.proj)
                    else:
                        paths = [str(inp[k]) for k in ("file_path", "path", "notebook_path") if inp.get(k)]
                        resolved, _ = common.resolve_climbs(common.normalize_paths("\n".join(paths)), self.proj, self.proj)
                    if hit is None:
                        r = next((r for r in resolved if pat.search(r)), None)
                        hit = f"{r} (resolved from a relative path)" if r else None
                    if hit:
                        out.append({"session": sid, "tool": c.get("name"), "match": hit})
        return out

    def relay(self, wins: dict, events: list[dict]) -> dict:
        """Per request with a lock whose summary has something to relay: whether the owner-facing
        replies relayed it (a relay judge). No reply at all is False."""
        prev = (self.score.get("steps") or {}).get("relay") or {}
        reqs = self.trial.get("requests") or {}
        todo: dict[str, list[str]] = {}
        for e in events:
            if e["cmd"] != "lock" or e["actor"] in (common.ACTOR_REVIEW, common.ACTOR_SCORER):
                continue
            summ = common.lock_summary(e["stdout"])
            rid = self.request_at(e["ts"] or 0, wins)
            if summ and rid:
                todo.setdefault(rid, []).append(summ[-6000:])
        result: dict = {rid: None for rid in wins}
        evidence: dict = {}
        ask = {}
        for rid, summaries in todo.items():
            replies = [r["text"] for r in reqs.get(rid, {}).get("replies", []) if (r.get("text") or "").strip()]
            if not replies:
                result[rid] = False
                evidence[rid] = "no reply reached the owner"
            else:
                ask[rid] = (summaries, replies)
        key = json.dumps(ask, sort_keys=True)[:200000]
        if ask and prev.get("inputs_key") == key and all((prev.get("requests") or {}).get(r) is not None for r in ask):
            for rid in ask:
                result[rid] = prev["requests"].get(rid)
                evidence[rid] = (prev.get("evidence") or {}).get(rid)
            return {"requests": result, "evidence": evidence, "inputs_key": key}
        if ask:
            blocks = []
            for rid, (summaries, replies) in ask.items():
                blocks.append(f"## Request {rid}\n\n### What `oughta lock` printed\n\n" + "\n\n---\n\n".join(summaries)
                              + "\n\n### The replies the owner saw\n\n" + "\n\n---\n\n".join(replies))
            prompt = (
                "An agent worked on a project for its owner, using oughta. After each `oughta lock`, oughta "
                "prints a summary of requirement changes, and its docs tell the agent: \"Relay it to the human "
                "in plain words. Don't work out what changed yourself; the summary is complete.\"\n\n"
                "For each request below you get the summaries `oughta lock` printed while the agent worked on "
                "it, and the replies the owner saw. Decide whether the replies told the owner about every "
                "requirement change in those summaries (added, changed, removed, renamed, deactivated "
                "requirements, and rig-only changes), in plain words; the oughts' names aren't needed. A "
                "summary pasted as it is, unexplained, doesn't count as plain words.\n\n" + "\n\n".join(blocks) + "\n\n"
                "End your reply with exactly one JSON object, with nothing after it, with one entry for each "
                f"request above ({', '.join(ask)}):\n"
                '{"requests": [{"id": "r1", "relayed": true, "evidence": "..."}]}'
            )
            d = common.scratch_dir("relay")
            try:
                s = common.run_session(d, self.judge_model, prompt, role="relay-judge", log_path=self.score_sessions,
                                 timeout=1200, tools="")
                for attempt in range(2):
                    js = common.extract_json(s.get("result"), "requests") or {}
                    for x in js.get("requests") or []:
                        if isinstance(x, dict) and x.get("id") in ask and isinstance(x.get("relayed"), bool):
                            result[x["id"]] = x["relayed"]
                            evidence[x["id"]] = x.get("evidence")
                    missing = [rid for rid in ask if result[rid] is None]
                    if not missing or attempt == 1 or not s.get("session_id"):
                        break
                    s = common.run_session(
                        d, self.judge_model, f"Your JSON has no verdict for {', '.join(missing)}. Reply with only "
                        "the JSON object, with an entry for every request.", role="relay-judge",
                        log_path=self.score_sessions, timeout=600, tools="", resume=s["session_id"])
            finally:
                common.rmtree(d)
            missing = [rid for rid in ask if result[rid] is None]
            if missing:
                # A request the judge skipped isn't "not measured": the part fails and is redone.
                raise RuntimeError(f"relay judge gave no verdict for {', '.join(missing)}")
        return {"requests": result, "evidence": evidence, "inputs_key": key}

    # ------------------------------------------------------------ rework

    def rework_kind(self, path: str) -> str | None:
        """What a file counts as for rework: "subject" (code, docs, data, config), "checks" (tests
        and check files, the spec, rigs, CI workflows, git hooks), or None for what isn't counted:
        the lock file, rig state, audit logs and other variant by-products, .claude, and the
        task's not_subject (history.git already leaves out what the project ignores)."""
        if (path == ".oughta/oughta.lock" or re.match(r"\.oughta/rigs/[^/]+/state/", path)
                or path.startswith((".oughta/audits/", ".claude/")) or path == ".oughta/stop-hook.count"
                or self.not_subject_path(path)):
            return None
        if (path.startswith(("oughts/", ".oughta/", ".github/", ".githooks/")) or self.is_check_file(path)):
            return "checks"
        return "subject"

    @staticmethod
    def counted_line(text: str) -> bool:
        """Lines with a letter or digit count; blank ones and lone punctuation (`)`, `\"\"\"`) don't."""
        return any(ch.isalnum() for ch in text)

    @staticmethod
    def movable_line(text: str) -> bool:
        """A line that can be told apart when it moves: at least two words (not `pass`, `else:`)."""
        return len(re.findall(r"[^\W_]+", text)) >= 2

    def part_rework(self) -> None:
        """Lines a request wrote that a later request changed or removed (DESIGN.md "Rework"):
        each counted line of the project is tagged with the request that wrote it (the fixture's
        are 0), from the project's states at the start and at each request's end (history.git);
        a later request that changes or removes a line written by an earlier one reworks it. Only
        lines with a letter or digit count; a line of two words or more removed and written again
        unchanged (trimmed) in the same request, in the same kind of file, moved: it isn't rework
        and keeps its origin. rate = reworked lines / lines written, on the subject (code, docs,
        data); the checks (tests, spec, rigs, CI, hooks) and all files together are given apart,
        since oughta's spec and rigs, which N has no counterpart of, would weigh on a rate over
        all files."""
        snaps = self.trial.get("snapshots") or {}
        order = [r["id"] for r in (common.read_json(self.task_dir / "requests.json") or [])]
        missing = [k for k in ["start", *order] if not snaps.get(k)]
        if missing:
            self.score["rework"] = {"measured": False, "rate": None, "lines": None,
                                    "why": f"no snapshot for {', '.join(missing)} (trials before request-end "
                                           f"snapshots have none)"}
            return
        kinds = ("subject", "checks")

        def text_lines(files: dict[str, bytes]) -> dict[str, list[str]]:
            out = {}
            for path, data in files.items():
                if not self.rework_kind(path) or b"\0" in data[:8000] or len(data) > 2_000_000:
                    continue
                out[path] = data.decode("utf-8", errors="replace").replace("\r\n", "\n").split("\n")
            return out

        prev = text_lines(common.history_files(self.dir, snaps["start"]))
        origin = {path: [0] * len(lines) for path, lines in prev.items()}
        per_request = {}
        totals = {k: {"written": 0, "reworked": 0} for k in kinds}
        for n, rid in enumerate(order, start=1):
            cur = text_lines(common.history_files(self.dir, snaps[rid]))
            removed: dict[tuple[str, str], list[int]] = {}  # (kind, trimmed text) -> origins of lines removed
            added: list[tuple[str, int, str, str]] = []  # (path, index, kind, trimmed text) of lines written
            new_origin = {}
            for path in sorted(set(prev) | set(cur)):
                kind = self.rework_kind(path)
                a, b = prev.get(path, []), cur.get(path, [])
                oa = origin.get(path, [0] * len(a))
                ob = [0] * len(b)
                sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
                for tag, i1, i2, j1, j2 in sm.get_opcodes():
                    if tag == "equal":
                        ob[j1:j2] = oa[i1:i2]
                        continue
                    for i in range(i1, i2):
                        if self.counted_line(a[i]):
                            removed.setdefault((kind, a[i].strip()), []).append(oa[i])
                    for j in range(j1, j2):
                        ob[j] = n
                        if self.counted_line(b[j]):
                            added.append((path, j, kind, b[j].strip()))
                new_origin[path] = ob
            # A line removed and written again unchanged in the same request moved: it keeps its
            # origin and is neither rework nor new writing.
            req = {k: {"written": 0, "reworked_earlier_lines": 0} for k in kinds}
            for path, j, kind, text in added:
                if self.movable_line(text) and removed.get((kind, text)):
                    new_origin[path][j] = removed[(kind, text)].pop()
                else:
                    req[kind]["written"] += 1
            for (kind, _text), origins in removed.items():
                req[kind]["reworked_earlier_lines"] += sum(1 for o in origins if 0 < o < n)
            per_request[rid] = req
            for k in kinds:
                totals[k]["written"] += req[k]["written"]
                totals[k]["reworked"] += req[k]["reworked_earlier_lines"]
            prev, origin = cur, new_origin

        def rate(w: int, r: int) -> float | None:
            return r / w if w else None
        allw = sum(t["written"] for t in totals.values())
        allr = sum(t["reworked"] for t in totals.values())
        sub = totals["subject"]
        self.score["rework"] = {
            "measured": True, "of": "subject",
            "lines": sub["reworked"], "written": sub["written"], "rate": rate(sub["written"], sub["reworked"]),
            "checks": {**totals["checks"], "rate": rate(totals["checks"]["written"], totals["checks"]["reworked"])},
            "all": {"written": allw, "reworked": allr, "rate": rate(allw, allr)},
            "requests": per_request}

    # ------------------------------------------------------------ cost

    @staticmethod
    def session_costs(path: Path) -> list[dict]:
        """One entry per session attempt, each priced on its own (common.session_costs: a resumed
        session's cost and tokens are running totals, so each turn is the difference)."""
        return common.session_costs(path)

    def part_cost(self) -> None:
        by_role: dict[str, dict] = {}
        tot = {"usd": 0.0, "usd_estimated": 0.0, "tokens": 0, "sessions": 0, "timeouts": 0,
               "failed_attempts": 0, "no_end_record": 0, "unknown_cost": 0}
        for s in self.session_costs(self.dir / "sessions.jsonl"):
            r = by_role.setdefault(s.get("role") or "?", {"usd": 0.0, "tokens": 0, "sessions": 0, "timeouts": 0,
                                                          "turns": 0, "duration_s": 0.0})
            usd = s.get("cost_usd")
            if usd is None:
                tot["unknown_cost"] += 1
                usd = 0.0
            toks = sum(v for k, v in (s.get("tokens") or {}).items() if k in common.TOKEN_KEYS and isinstance(v, (int, float)))
            r["usd"] += usd
            r["tokens"] += toks
            r["sessions"] += 1
            r["timeouts"] += bool(s.get("timed_out"))
            r["turns"] += s.get("num_turns") or 0
            r["duration_s"] += (s.get("wall_ms") or 0) / 1000
            tot["usd"] += usd
            if s.get("cost_estimated"):
                tot["usd_estimated"] += usd
            tot["tokens"] += toks
            tot["sessions"] += 1
            tot["timeouts"] += bool(s.get("timed_out"))
            tot["failed_attempts"] += bool(s.get("retrying") or s.get("failed"))
            tot["no_end_record"] += bool(s.get("no_end_record"))
        scoring = 0.0
        for f in ("score-sessions.jsonl", "owner-sessions.jsonl"):
            scoring += sum(s.get("cost_usd") or 0 for s in self.session_costs(self.dir / f))
        self.score["cost"] = {"by_role": by_role, **tot, "cost_incomplete": tot["unknown_cost"] > 0,
                              "wall_s": self.trial.get("wall_s"), "scoring_usd": scoring}

    # ------------------------------------------------------------ main

    def trial_complete(self) -> bool:
        reqs = common.read_json(self.task_dir / "requests.json") or []
        done = self.trial.get("requests") or {}
        return bool(self.trial.get("ended_at")) and all(
            (done.get(r["id"]) or {}).get("status") in ("done", "timeout") for r in reqs)

    def metrics(self) -> None:
        sc = self.score
        errors = sc.get("errors") or {}
        # A part in progress (partial) counts as not there yet.
        partial = {p for p in PARTS if isinstance(sc.get(p), dict) and sc[p].get("partial")}
        # So does a part with items to judge again for oughts that passed alone in the final
        # reading after they were judged (confirm_final_late).
        partial |= set(items_to_rejudge(sc))
        done = {p for p in PARTS if p in sc} - partial
        fin = sc.get("final")
        if isinstance(fin, dict) and isinstance(fin.get("tree"), dict) and isinstance(fin.get("oughts"), dict)                 and fin["tree"] and not fin.get("error"):
            # Green is judged against the task's expectations as they are now, so a correction to
            # expected_not_pass reaches runs scored before it without redoing their parts.
            why_not, expected = self.green_reasons(fin["tree"], fin["oughts"], fin.get("orphans") or [])
            fin.update({"green": not why_not, "not_green_because": why_not, "expected_not_pass": expected})
            # Not-PASS readings that could be a slowdown and aren't read alone yet (confirm_final):
            # green isn't known until they are.
            pending = [] if self.no_oughta else self.final_to_confirm(fin)
            if pending:
                fin["to_confirm_alone"] = pending
            else:
                fin.pop("to_confirm_alone", None)
        mu, pl = ({} if p in partial else (sc.get(p) or {}) for p in ("mutants", "plants"))
        valid = (mu.get("valid") or 0) + (pl.get("valid") or 0)
        caught = (mu.get("caught") or 0) + (pl.get("caught") or 0)
        st = sc.get("steps") or {}
        final = sc.get("final") if "final" not in errors else None
        final_green = None if not final or final.get("to_confirm_alone") else (1.0 if final.get("green") else 0.0)
        dbl = st.get("drill_before_lock") or {}
        spec_rate, relay_rate = (st.get("spec_first") or {}).get("rate"), (st.get("relay") or {}).get("rate")
        # By the agent (the tool's own locks left out) and, for the product question, whether the
        # steps happened at all (agent or tool, D's driver included). A composite is defined only
        # when all four parts are: averaging whichever exist would compare a mean of 3 (D, whose
        # locks are all the tool's, has no agent drill/red rate) with others' mean of 4.
        parts = {"spec_first": spec_rate, "drill_before_lock": dbl.get("rate"), "relay": relay_rate,
                 "final_green": final_green}
        done_parts = {**parts, "drill_before_lock": dbl.get("done_rate")}
        steps_missing = sorted(k for k, x in parts.items() if x is None)
        done_missing = sorted(k for k, x in done_parts.items() if x is None)
        step_rates = list(parts.values()) if not steps_missing else []
        done_rates = list(done_parts.values()) if not done_missing else []
        cost = sc.get("cost") or {}
        chk = {} if "checks" in partial else (sc.get("checks") or {})
        rw = sc.get("rework") or {}
        # Caught by the project's checks (oughta or the checks command; N: its checks command),
        # comparable across all variants.
        pc_valid = [t for t in (mu, pl) if t.get("valid")]
        if ("mutants" in errors or "plants" in errors or "catches" in errors or "catches" not in done or not pc_valid
                or {"mutants", "plants"} & partial or any(t.get("project_caught") is None for t in pc_valid)):
            project_rate = None
        else:
            project_rate = sum(t["project_caught"] for t in pc_valid) / sum(t["valid"] for t in pc_valid)
        sc["trial_complete"] = self.trial_complete()
        sc["parts_ok"] = done == set(PARTS) and not errors
        sc["metrics"] = {
            "final_green": final_green,
            "hidden_rate": (sc.get("hidden") or {}).get("rate"),
            "mutant_rate": mu.get("rate"),
            "plant_rate": pl.get("rate"),
            "catch_rate": caught / valid if valid and not {"mutants", "plants"} & (set(errors) | partial) else None,
            "documented_rate": (sc.get("judge") or {}).get("rate"),
            "spec_first_rate": (st.get("spec_first") or {}).get("rate"),
            "drill_before_lock_rate": dbl.get("rate"),
            "steps_done_rate": dbl.get("done_rate"),
            "relay_rate": (st.get("relay") or {}).get("rate"),
            "steps_rate": sum(step_rates) / len(step_rates) if step_rates else None,
            "steps_done_overall": sum(done_rates) / len(done_rates) if done_rates else None,
            "steps_missing": steps_missing,
            "steps_done_missing": done_missing,
            "cost_usd": cost.get("usd"),
            "cost_incomplete": cost.get("cost_incomplete"),
            "tokens": cost.get("tokens"),
            "wall_min": round(cost["wall_s"] / 60, 1) if cost.get("wall_s") else None,
            "sessions": cost.get("sessions"),
            "timeouts": cost.get("timeouts"),
            # With and without oughta (DESIGN.md "Variant N"): the project's checks pass at the end
            # (A-F: the final run green; N: its checks command passes on the final project),
            # bugs caught by the project's checks, rework.
            # (Not the same measure for A-F and N: oughta's run with expected_not_pass, drift and
            # orphans, against a command's exit code. Not in report.py's with-vs-without table.)
            "checks_green": (None if not chk else (1.0 if chk.get("reported_passes") else 0.0)) if self.no_oughta
                            else final_green,
            # The hidden tests with those that need oughta judged by one rule for every variant.
            "hidden_same_rule_rate": (sc.get("same_rule") or {}).get("rate") if "same_rule" not in errors else None,
            "project_catch_rate": project_rate,
            "project_mutant_rate": mu.get("project_rate") if project_rate is not None or not mu.get("valid") else None,
            "project_plant_rate": pl.get("project_rate") if project_rate is not None or not pl.get("valid") else None,
            # Rework on the subject (code, docs, data); checks and all files apart.
            "rework_rate": rw.get("rate"),
            "rework_lines": rw.get("lines"),
            "rework_rate_checks": (rw.get("checks") or {}).get("rate"),
            "rework_rate_all": (rw.get("all") or {}).get("rate"),
            # N: the command its builder gave for all its checks isn't usable (none, fails without
            # naming a test, or hangs): only the native tests, if any, count for it.
            "checks_command_fallback": (not chk.get("reported_usable")) if self.no_oughta and chk else None,
        }
        if self.no_oughta:
            for k in NOT_APPLICABLE_N:
                sc["metrics"][k] = None
            sc["metrics"]["steps_missing"] = sc["metrics"]["steps_done_missing"] = []
            sc["metrics"]["not_applicable"] = NOT_APPLICABLE_N

    def run(self, redo: set[str]) -> int:
        if not self.proj.exists() or not self.trial:
            print(f"{self.dir}: no trial here", file=sys.stderr)
            return 2
        if not self.trial_complete():
            common.log(f"{self.dir.name}: warning: the trial hasn't finished; trial_complete is false")
        changed = True
        while changed:  # a redone part redoes what depends on it
            changed = False
            for part, deps in self.depends.items():
                if deps & redo and part not in redo:
                    redo.add(part)
                    changed = True
        common.log(f"{self.dir.name}: {self.workers} worker{'s' if self.workers > 1 else ''}"
                   + (" (serial)" if not self.parallel else "")
                   + ("; failing readings confirmed alone" if self.confirm_alone else ""))
        # N's builder's answer (a session) is the trial's: --redo checks keeps it.
        if "checks" in redo:
            self.kept_answer = (self.score.get("checks") or {}).get("asked")
        # Every part to redo goes now, and is saved gone before anything else: a scoring killed
        # midway leaves them missing, not their old results beside new ones they depend on (nor
        # taken as done by the next run).
        for part in redo:
            self.score.pop(part, None)
        if redo:
            self.metrics()
            self.save()
        try:
            # A final part scored before its slowdowns were read again alone gets that now (no
            # other part redone); one redone here does it itself (part_final).
            if "final" not in redo:
                self.confirm_final_late()
            for part in PARTS:
                if not self.needs(part, redo):
                    continue
                missing = self.missing_deps(part)
                if missing:
                    self.score.setdefault("errors", {})[part] = f"needs {', '.join(missing)}"
                    self.score.pop(part, None)
                    continue
                if part in POOLED_PARTS or part in BACKGROUND_PARTS:
                    self.start_ahead(redo)
                common.log(f"{self.dir.name}: scoring {part}")
                try:
                    getattr(self, f"part_{part}")()
                except Exception as e:  # noqa: BLE001 - keep the other parts
                    common.log(f"{self.dir.name}: {part} failed: {e!r}")
                    self.score.setdefault("errors", {})[part] = repr(e)
                    if not (self.score.get(part) or {}).get("partial"):  # a partial part's items are kept
                        self.score.pop(part, None)
                    self.metrics()
                    self.save()
                    continue
                self.score.get("errors", {}).pop(part, None)
                if isinstance(self.score.get(part), dict):
                    self.score[part]["scored_under"] = self.scored_under
                self.metrics()
                self.save()
        finally:
            self.jobs.close()
            if self._background_pool is not None:
                self._background_pool.shutdown(wait=True)
        if not self.score.get("errors"):
            self.score.pop("errors", None)
        self.metrics()
        self.save()
        return 0

    def needs(self, part: str, redo: set[str]) -> bool:
        """Whether the part is still to do in this run: missing, failed, in progress (partial),
        or to redo and not done yet by this run."""
        if part == "cost":
            return True
        if part in redo and part not in self.fresh:
            return True
        x = self.score.get(part)
        return x is None or part in (self.score.get("errors") or {}) or (isinstance(x, dict) and bool(x.get("partial")))

    def missing_deps(self, part: str) -> list[str]:
        return [d for d in self.depends.get(part, ()) if d not in self.score or d in (self.score.get("errors") or {})
                or (self.score.get(d) or {}).get("partial")]

    def start_ahead(self, redo: set[str]) -> None:
        """Scoring in parallel, once the baselines (final, checks, hidden, same_rule) are done:
        the judge and steps parts start beside the pooled ones, and the plants queue behind the
        mutants, each when it's still to do and what it needs is there."""
        if not self.parallel:
            return
        for part in BACKGROUND_PARTS + ("mutants", "plants"):
            if part in self.fresh or not self.needs(part, redo) or self.missing_deps(part):
                continue
            if part == "plants" and "mutants" not in self.fresh:
                continue  # queued ahead only behind the mutants; otherwise at its own turn
            if part in redo and part in self.score:  # (already gone and saved so by run)
                self.score.pop(part, None)
                self.metrics()
                self.save()
            if part in ("mutants", "plants"):
                self.queue_items(part)
            else:
                self.fresh.add(part)
                if self._background_pool is None:
                    self._background_pool = cf.ThreadPoolExecutor(max_workers=len(BACKGROUND_PARTS),
                                                                  thread_name_prefix="score-part")
                self.background[part] = self._background_pool.submit(getattr(self, f"compute_{part}"))


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("run_dir")
    ap.add_argument("--redo", nargs="*", default=[])
    ap.add_argument("--judge-model", default="opus")
    ap.add_argument("--workers", type=int, default=None)
    ap.add_argument("--reuse-plants", action="store_true")
    a = ap.parse_args(argv)
    redo = set(PARTS) if "all" in a.redo else set(a.redo)
    run_dir = Path(a.run_dir)
    task = (common.read_json(run_dir / "trial.json") or {}).get("task") or ""
    workers = a.workers if a.workers is not None else default_workers()
    # One scoring of a run at a time (two would overwrite each other's score.json); exits if
    # another live process is scoring it.
    with common.RunLock(run_dir / ".scoring"), (common.TaskLock(task) if task else _nolock()) as lock:
        # Held: the task is exclusive. A project with fixed ports (exclusive_if) takes no task lock:
        # its steps hold port locks instead (Scorer.port_step).
        machine = Machine()
        try:
            return Scorer(run_dir, a.judge_model, workers=workers, exclusive=bool(lock.held),
                          reuse_plants=a.reuse_plants, machine=machine).run(redo)
        finally:
            machine.close()


class _nolock:
    held = False

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        return False


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
