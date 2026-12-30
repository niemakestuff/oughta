"""Run a list of trials with bounded concurrency, scoring each one as it finishes.

Usage: run_batch.py [TRIAL ...] [--file FILE] [--concurrency N] [--no-score] [--score-only]
                    [--binary PATH] [--judge-model MODEL] [--timeout MINUTES]

  TRIAL          TASK:VARIANT:MODEL:REP, e.g. todo:C:sonnet:2 (VARIANT A-F, or N: no oughta)
  --file         a file with one TRIAL per line (blank lines and # comments ignored)
  --concurrency  trials at once (default 3)
  --no-score     only run the trials
  --score-only   only score (trials already run)
  --binary       passed to run_trial.py (a stand-in binary for every variant)
  --judge-model  passed to score_trial.py (default opus)
  --timeout      per-session timeout in minutes, passed to run_trial.py

One status line per event on stdout. Each trial's output goes to RUN_DIR/run_trial.log and
RUN_DIR/score.log. A trial that stops on API errors (exit 3) is re-run after 10 minutes, at most
twice. While the file obench/HOLD exists, no new trial starts (running ones go on).

Tasks marked "exclusive" in tasks/<task>/expectations.json (they use fixed ports or other
machine-wide resources) never have two trials, or a trial and a scoring, at once: the batch
starts another task's trial instead of waiting, and run_trial.py and score_trial.py also take a
lock file per task (obench/locks/), so separate batches keep to it too.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402
import score_trial  # noqa: E402
import sweep  # noqa: E402

_print_lock = threading.Lock()


def say(msg: str) -> None:
    with _print_lock:
        print(f"{time.strftime('%H:%M:%S')} {msg}", flush=True)


def parse_trials(args: list[str], file: str | None) -> list[tuple[str, str, str, str]]:
    items = list(args)
    if file:
        for line in Path(file).read_text(encoding="utf-8").splitlines():
            line = line.split("#", 1)[0].strip()
            if line:
                items.append(line)
    out = []
    for it in items:
        parts = it.split(":")
        if len(parts) != 4 or parts[1] not in ("A", "B", "C", "D", "E", "F", "G", "N"):
            raise SystemExit(f"bad trial {it!r}: want TASK:VARIANT:MODEL:REP")
        out.append(tuple(parts))
    return out


def run_logged(cmd: list[str], log: Path, tied: bool = False) -> int:
    """Runs cmd with its output appended to log. tied: in a job that ends it, with everything it
    started, when this batch ends, however it ends (a scoring saves as it goes, so a killed batch
    leaves no scoring running on beside the next batch's)."""
    log.parent.mkdir(parents=True, exist_ok=True)
    with open(log, "a", encoding="utf-8") as f:
        f.write(f"\n=== {common.now_iso()} {' '.join(cmd)}\n")
        f.flush()
        job = common._Job() if tied else None  # noqa: SLF001 - a kill-on-close job object
        try:
            proc = subprocess.Popen(cmd, stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
            if job is not None and not job.add(proc) and os.name == "nt":
                say(f"warning: {Path(cmd[1]).name} isn't tied to this batch (no job object)")
            return proc.wait()
        finally:
            if job is not None:
                job.close()


START_5H = float(os.environ.get("OBENCH_START_5H", 75))
START_7D = float(os.environ.get("OBENCH_START_7D", 88))


def usage_gate() -> str | None:
    """Why no trial or scoring should start now: the plan's usage is past the start threshold
    (OBENCH_START_5H / OBENCH_START_7D, below the 90%/92% hold), so what runs can finish before
    the hold. None when under it or unreadable (the usage watcher covers unreadable). The usage
    comes from OBENCH_USAGE_CMD (default: bash ~/.claude/check-usage.sh), printing JSON as
    {"five_hour": {"utilization": N, "resets_at": T}, "seven_day": {...}}; without it, no gate."""
    command = os.environ.get("OBENCH_USAGE_CMD")
    script = Path.home() / ".claude" / "check-usage.sh"
    if not command and not script.exists():
        return None
    try:
        out = subprocess.run(command if command else ["bash", str(script)], shell=bool(command),
                             capture_output=True, text=True, timeout=60).stdout
        u = json.loads(out.strip().splitlines()[-1])
        five, seven = u["five_hour"]["utilization"], u["seven_day"]["utilization"]
    except Exception:  # noqa: BLE001 - unreadable: not this gate's call
        return None
    if five >= START_5H:
        return f"5-hour usage {five:.0f}% >= {START_5H:.0f}% (resets {u['five_hour'].get('resets_at')})"
    if seven >= START_7D:
        return f"7-day usage {seven:.0f}% >= {START_7D:.0f}% (resets {u['seven_day'].get('resets_at')})"
    return None


def wait_hold(deadline: float | None = None) -> bool:
    """Waits while the HOLD file is present or usage is past the start threshold. False when the
    batch's start window (deadline) ends first: what would start then couldn't finish before the
    batch's own time limit, so it's left for the next run."""
    hold = common.OBENCH / "HOLD"
    announced = None
    while True:
        why = "HOLD file present" if hold.exists() else usage_gate()
        if not why:
            return True
        if deadline is not None and time.time() > deadline:
            return False
        kind = why.split(" usage")[0]  # announced once per kind, not again as the % moves
        if kind != announced:
            say(f"{why}: waiting before starting the next one")
            announced = kind
        time.sleep(300)


def fmt(x, pct=False) -> str:
    if x is None:
        return "-"
    return f"{x * 100:.0f}%" if pct else f"{x:.2f}"


def work(trial: tuple[str, str, str, str], a: argparse.Namespace) -> None:
    task, variant, model, rep = trial
    name = f"{task}-{variant}-{model}-{rep}"
    run_dir = common.RUNS / name
    if not a.score_only:
        for attempt in range(3):
            if not wait_hold(a.deadline):
                say(f"{name}: start window over while waiting, left for the next run")
                return
            say(f"{name}: trial starting" + (f" (attempt {attempt + 1})" if attempt else ""))
            t0 = time.time()
            cmd = [sys.executable, str(common.HARNESS / "run_trial.py"), task, variant, model, rep]
            if a.binary:
                cmd += ["--binary", a.binary]
            if a.timeout:
                cmd += ["--timeout", str(a.timeout)]
            code = run_logged(cmd, run_dir / "run_trial.log")
            cost = sum(s.get("cost_usd") or 0 for s in common.session_costs(run_dir / "sessions.jsonl"))
            say(f"{name}: trial exit {code} ({(time.time() - t0) / 60:.1f} min, ${cost:.2f} so far)")
            if code != 3:
                break
            if attempt < 2:
                time.sleep(600)
        if code != 0:
            say(f"{name}: not scored, trial exit {code} (see {run_dir / 'run_trial.log'})")
            return
    if a.no_score:
        return
    if not wait_hold(a.deadline):
        say(f"{name}: start window over while waiting, scoring left for the next run")
        return
    t0 = time.time()
    cmd = [sys.executable, str(common.HARNESS / "score_trial.py"), str(run_dir), "--judge-model", a.judge_model]
    code = run_logged(cmd, run_dir / "score.log", tied=True)
    sc = common.read_json(run_dir / "score.json") or {}
    m = sc.get("metrics") or {}
    flags = ""
    if not (sc.get("trial_complete") and sc.get("parts_ok")):
        flags = (f" [INCOMPLETE: trial_complete={sc.get('trial_complete')}, "
                 f"errors={sorted(sc.get('errors') or {})}]")
    say(f"{name}: scored (exit {code}, {(time.time() - t0) / 60:.1f} min): green {fmt(m.get('final_green'), True)}, "
        f"hidden {fmt(m.get('hidden_rate'), True)}, caught {fmt(m.get('catch_rate'), True)}, "
        f"documented {fmt(m.get('documented_rate'), True)}, steps {fmt(m.get('steps_rate'), True)}, "
        f"done {fmt(m.get('steps_done_overall'), True)}, by the project's checks {fmt(m.get('project_catch_rate'), True)}, "
        f"rework {fmt(m.get('rework_rate'), True)}, ${fmt(m.get('cost_usd'))}"
        f"{'+' if m.get('cost_incomplete') else ''}, {m.get('wall_min')} min{flags}")


def swept(a: argparse.Namespace) -> None:
    """Stops bench processes orphaned by a killed trial or scoring (harness/sweep.py)."""
    try:
        gone = sweep.sweep()
    except Exception as e:  # noqa: BLE001 - a sweep failing must not stop the batch
        say(f"sweep failed: {e!r}")
        return
    if gone:
        say(f"stopped {len(gone)} orphaned bench processes (e.g. {(gone[0]['cmd'] or '')[:100]})")


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("trials", nargs="*")
    ap.add_argument("--file")
    ap.add_argument("--concurrency", type=int, default=3)
    ap.add_argument("--no-score", action="store_true")
    ap.add_argument("--score-only", action="store_true")
    ap.add_argument("--binary")
    ap.add_argument("--judge-model", default="opus")
    ap.add_argument("--timeout", type=float)
    ap.add_argument("--start-until", type=float, metavar="MINUTES",
                    help="start no trial after this many minutes; the batch ends when the running ones do "
                         "(so a batch fits a time-limited runner; run it again for the rest)")
    a = ap.parse_args(argv)
    trials = parse_trials(a.trials, a.file)
    if not trials:
        ap.error("no trials given")
    say(f"{len(trials)} trials, {a.concurrency} at a time")
    def done(t) -> bool:
        run_dir = common.RUNS / "-".join(t)
        if a.no_score:
            tr = common.read_json(run_dir / "trial.json") or {}
            return bool(tr.get("ended_at"))
        sc = common.read_json(run_dir / "score.json") or {}
        # A score stored before a scoring rule it lacks (score_trial.score_outdated) is scored
        # again: its next scoring adds that, nothing redone.
        return bool(sc.get("trial_complete") and sc.get("parts_ok")) and not score_trial.score_outdated(sc)

    left = [t for t in trials if not done(t)]
    if len(left) < len(trials):
        say(f"{len(trials) - len(left)} already done, skipped")
    pending = left
    swept(a)
    t_start = time.time()
    a.deadline = t_start + a.start_until * 60 if a.start_until is not None else None
    busy: set[str] = set()  # exclusive tasks with a trial running here
    cond = threading.Condition()
    exclusive = {t[0]: common.expectations(t[0]).get("exclusive") for t in trials}

    def take():
        with cond:
            while True:
                if not pending:
                    return None
                if a.start_until is not None and time.time() - t_start > a.start_until * 60:
                    say(f"start window over: {len(pending)} trials left for the next run")
                    pending.clear()
                    return None
                for t in pending:
                    if not (exclusive[t[0]] and t[0] in busy):
                        pending.remove(t)
                        if exclusive[t[0]]:
                            busy.add(t[0])
                        return t
                cond.wait()

    def worker() -> None:
        while True:
            t = take()
            if t is None:
                return
            try:
                work(t, a)
            except Exception as e:  # noqa: BLE001 - one trial's harness error doesn't stop the batch
                say(f"{':'.join(t)}: harness error {e!r}")
            finally:
                swept(a)
                with cond:
                    busy.discard(t[0])
                    cond.notify_all()

    threads = [threading.Thread(target=worker) for _ in range(max(1, a.concurrency))]
    for th in threads:
        th.start()
    for th in threads:
        th.join()
    say("batch done")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
