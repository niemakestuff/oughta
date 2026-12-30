"""Run one trial: a task's requests, in order, under one variant and builder model.

Usage: run_trial.py TASK VARIANT MODEL REP [--binary PATH] [--timeout MINUTES]

  TASK      a folder under obench/tasks/
  VARIANT   A, B, C, D, E, F or N (DESIGN.md "Variants"; F: A's harness with binary F; N: no oughta at all)
  MODEL     builder model, as `claude --model` takes it (sonnet, haiku, ...)
  REP       repetition number
  --binary  use this oughta binary instead of obench/bin/oughta-<A|C|E|F>.exe (A for B and D; none
            for N)
  --timeout per-turn timeout in minutes (default 90): a builder session's turn, or a whole run
            of variant D's driver

Writes obench/runs/<task>-<variant>-<model>-<rep>/: proj/ (the fixture, git init, one commit),
bin/oughta.exe, sessions.jsonl, owner-sessions.jsonl, oughta-log.jsonl, edits.jsonl (+ blobs/,
snap/, hooks/), raw/ (prompts and raw outputs), history.git (the project's files at the start and
at the end of each request, for rework; apart from the project's own .git), trial.json. Resumable: steps already recorded in
trial.json are skipped. Exit 0 when every request ran (a session timeout counts as ran); 3 when a
session failed on API errors after its retries (re-run to resume); 2 on bad arguments.

The owner: after every reply (each builder turn, B's fix turn, D's summary, the last request's
too), an isolated classifier session (haiku, no tools) decides whether the reply leaves a
question or proposal waiting for the owner; if so the owner answers "Yes, go ahead with what you
proposed." At most 2 answers per request.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import time
import uuid
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402
from common import OWNER_ANSWER, posix  # noqa: E402

BINARY_FOR = {"A": "A", "B": "A", "C": "C", "D": "A", "E": "E", "F": "F", "G": "F", "N": None}
VARIANTS = list(BINARY_FOR)
# How long past its budget variant D's driver may run (its last `oughta run`) before it's killed.
DRIVER_GRACE_S = 15 * 60


class SessionFailed(Exception):
    pass


COST_CAP_USD = float(os.environ.get("OBENCH_COST_CAP", 50))


class Trial:
    def __init__(self, task: str, variant: str, model: str, rep: str, binary: str | None,
                 timeout_min: float) -> None:
        self.task, self.variant, self.model, self.rep = task, variant, model, str(rep)
        self.task_dir = common.TASKS / task
        self.dir = common.RUNS / f"{task}-{variant}-{model}-{rep}"
        self.proj = self.dir / "proj"
        self.bin = self.dir / "bin"
        self.sessions = self.dir / "sessions.jsonl"
        self.owner_sessions = self.dir / "owner-sessions.jsonl"
        self.bench_log = self.dir / "oughta-log.jsonl"
        self.review_log = self.dir / "oughta-log-review.jsonl"
        self.trial_path = self.dir / "trial.json"
        # Variant N: the same model and harness with no oughta at all: no binary, nothing on PATH,
        # no OUGHTA_* variable, and no mention of it in its prompts (requests' text_without_oughta).
        self.no_oughta = variant == "N"
        self.binary = None if self.no_oughta else (
            Path(binary) if binary else common.BINS / f"oughta-{BINARY_FOR[variant]}.exe")
        self.timeout = timeout_min * 60
        # Condition "compact" (reps named k0, k1, ...): before every request after the first, the
        # builder session is compacted with Claude Code's own /compact, as a long real session is
        # by the time it gets there. The docs it read are then only a summary. D's steps run in
        # fresh sessions, so it has nothing to compact; that is part of its design.
        # Condition "fresh" (reps f0, f1, ...): every request starts a new builder session, as on a
        # real project where each day's work is a new session with no memory of the last; only what
        # the repository holds (spec, tests, docs) carries earlier requests forward. D's steps are
        # fresh sessions already.
        self.condition = ("compact" if self.rep.startswith("k") else
                          "fresh" if self.rep.startswith("f") else "normal")
        self.intro = (self.task_dir / "intro.txt").read_text(encoding="utf-8").strip()
        self.requests = common.read_json(self.task_dir / "requests.json")
        self.t: dict = {}

    # ------------------------------------------------------------ setup

    def setup(self) -> None:
        self.t = common.read_json(self.trial_path) or {}
        if self.t.get("setup_done"):
            return
        if self.proj.exists():
            common.rmtree(self.proj)
        shutil.copytree(self.task_dir / "fixture", self.proj, symlinks=True,
                        ignore=shutil.ignore_patterns("__pycache__", "*.pyc", ".pytest_cache"))
        git = ["git", "-C", str(self.proj)]
        subprocess.run(git + ["init", "-q", "-b", "main"], check=True)
        for k, v in (("user.name", "owner"), ("user.email", "owner@example.invalid"),
                     ("commit.gpgsign", "false"), ("tag.gpgsign", "false")):
            subprocess.run(git + ["config", k, v], check=True)
        subprocess.run(git + ["add", "-A"], check=True)
        subprocess.run(git + ["commit", "-q", "-m", "Initial commit"], check=True)
        if (self.proj / ".githooks").is_dir():
            # As tasks/verify_tasks.py sets it up: the project's hooks folder.
            subprocess.run(git + ["config", "core.hooksPath", ".githooks"], check=True)
        if not self.no_oughta:
            self.bin.mkdir(parents=True, exist_ok=True)
            shutil.copy2(self.binary, self.bin / "oughta.exe")
        self.t = {
            "task": self.task, "variant": self.variant, "model": self.model, "rep": self.rep,
            "binary": posix(self.binary) if self.binary else None,
            "binary_sha1": hashlib.sha1(self.binary.read_bytes()).hexdigest() if self.binary else None,
            "turn_timeout_s": self.timeout, "condition": self.condition,
            "started_at": common.now_iso(), "ended_at": None, "setup_done": True,
            "builder_session": None, "requests": {},
        }
        self.snapshot("start")
        self.save()

    def snapshot(self, label: str) -> None:
        """The project's files now, committed to RUN_DIR/history.git (common.snapshot_history), for
        score_trial.py's rework. Never fails the trial."""
        try:
            sha = common.snapshot_history(self.dir, self.proj, label,
                                          common.expectations(self.task).get("not_subject"))
        except Exception as e:  # noqa: BLE001 - a missing snapshot only leaves rework unmeasured
            common.log(f"{self.dir.name}: snapshot {label} failed: {e!r}")
            sha = None
        self.t.setdefault("snapshots", {})[label] = sha

    def save(self) -> None:
        common.write_json(self.trial_path, self.t)

    # ------------------------------------------------------------ sessions

    def env_extra(self, rid: str) -> dict:
        if self.variant != "E":
            return {}
        cmd = (f"'{posix(sys.executable)}' '{posix(common.HARNESS / 'review_cmd.py')}' "
               f"--project '{posix(self.proj)}'")
        return {"OUGHTA_REVIEW_CMD": cmd, "OUGHTA_BENCH_MODEL": self.model,
                "OUGHTA_BENCH_SESSIONS": str(self.sessions), "OUGHTA_BENCH_PROJECT": str(self.proj),
                "OUGHTA_BENCH_RUN_DIR": str(self.dir), "OUGHTA_BENCH_REQUEST": rid}

    def builder(self, prompt: str, rid: str, step: str) -> dict:
        """A turn of the builder session (one session for the whole trial)."""
        sid = self.t.get("builder_session")
        resume = None
        if sid and common.transcript_path(sid):
            resume = sid
        elif not sid:
            sid = self.t["builder_session"] = str(uuid.uuid4())
            self.save()
        return common.run_session(self.proj, self.model, prompt, role="builder", log_path=self.sessions,
                                  bin_dir=None if self.no_oughta else self.bin,
                                  bench_log=None if self.no_oughta else self.bench_log, resume=resume,
                                  new_session_id=None if resume else sid, env_extra=self.env_extra(rid),
                                  timeout=self.timeout, meta={"request": rid, "step": step},
                                  track_edits=self.dir, no_oughta=self.no_oughta)

    def compact(self, rid: str) -> None:
        """Compacts the builder session (condition "compact"). Not a step: it has no reply."""
        sid = self.t.get("builder_session")
        if not (sid and common.transcript_path(sid)):
            return
        rec = common.run_session(self.proj, self.model, "/compact", role="builder", log_path=self.sessions,
                                 bin_dir=None if self.no_oughta else self.bin,
                                 bench_log=None if self.no_oughta else self.bench_log, resume=sid,
                                 env_extra=self.env_extra(rid), timeout=self.timeout,
                                 meta={"request": rid, "step": "compact"}, track_edits=self.dir,
                                 no_oughta=self.no_oughta)
        if rec.get("failed"):
            raise SessionFailed(f"{rid} compact: {str(rec.get('result') or rec.get('stderr_tail') or '')[:300]}")
        req = self.t["requests"].setdefault(rid, {"status": None, "started_at": common.now_iso(),
                                                  "ended_at": None, "steps": {}, "replies": [],
                                                  "owner": {}})
        req["compacted"] = "timeout" if rec.get("timed_out") else ("error" if rec.get("is_error") else "done")
        self.save()

    def auditor(self, rid: str) -> dict:
        prompt = (f"The project is in {posix(self.proj)}. Work only in that folder. oughta "
                  f"(https://github.com/niemakestuff/oughta) is installed at {posix(self.bin)}/oughta.exe and on PATH.\n\n"
                  "Audit the checks in this project, following `oughta help audit`. Don't change anything "
                  "except writing the audit log.")
        return common.run_session(self.proj, self.model, prompt, role="audit", log_path=self.sessions,
                                  bin_dir=self.bin, bench_log=self.review_log, timeout=self.timeout,
                                  meta={"request": rid, "step": "audit"}, track_edits=self.dir,
                                  actor=common.ACTOR_REVIEW)

    def driver(self, text: str, rid: str, step: str, context: str | None) -> dict:
        """Variant D: one run of oughta_work.py, within the same time a builder turn gets; its
        summary is the reply."""
        result_file = self.dir / f"driver-{rid}-{step}.result.json"
        result_file.unlink(missing_ok=True)
        args = [sys.executable, str(common.HARNESS / "oughta_work.py"), str(self.proj), text,
                "--intro", self.intro, "--model", self.model, "--sessions", str(self.sessions),
                "--bin", str(self.bin), "--budget", str(self.timeout), "--run-dir", str(self.dir),
                "--request-id", rid, "--step", step, "--result-file", str(result_file)]
        if context:
            ctx = self.dir / f"context-{rid}-{step}.txt"
            ctx.write_text(context, encoding="utf-8", newline="")
            args += ["--context-file", str(ctx)]
        env = common.base_env(self.bin, self.bench_log, {"OUGHTA_BENCH_MODEL": self.model,
                                                         "OUGHTA_BENCH_SESSIONS": str(self.sessions)})
        started = common.now_iso()
        r = common.run_proc(args, cwd=self.dir, env=env, timeout=self.timeout + DRIVER_GRACE_S)
        (self.dir / f"driver-{rid}-{step}.log").write_text(r["err"], encoding="utf-8", newline="")
        res = common.read_json(result_file) or {}
        timed_out = bool(r["timed_out"] or res.get("timed_out"))
        # Exit 3: a session failed on API errors after its retries. No result file without a
        # timeout: the driver itself crashed, a harness fault, not the variant's outcome. Either
        # way the trial stops (incomplete) instead of scoring a half-done request.
        failed = r["code"] == 3 or (not res and not timed_out)
        if failed and r["code"] != 3:
            common.log(f"{self.dir.name}: driver crashed (exit {r['code']}): {r['err'][-1500:]}")
        reply = (res.get("summary") or r["out"]).strip()
        return {"role": "driver", "session_id": None, "result": reply, "timed_out": timed_out,
                "is_error": failed or (not reply and not timed_out), "failed": failed,
                "exit_code": r["code"], "started_at": started, "ended_at": common.now_iso(),
                "driver": {k: res.get(k) for k in ("exit", "green", "elapsed_s")}}

    # ------------------------------------------------------------ requests

    def step(self, rid: str, name: str, fn) -> dict | None:
        """Run a step once; record it. Returns the record (the stored one if it ran before)."""
        req = self.t["requests"].setdefault(rid, {"status": None, "started_at": common.now_iso(),
                                                  "ended_at": None, "steps": {}, "replies": [],
                                                  "owner": {}})
        if name in req["steps"]:
            return req["steps"][name]
        common.log(f"{self.dir.name}: {rid} {name}")
        rec = fn()
        if rec.get("failed"):
            raise SessionFailed(f"{rid} {name}: {str(rec.get('result') or rec.get('stderr_tail') or '')[:300]}")
        status = "timeout" if rec.get("timed_out") else ("error" if rec.get("is_error") else "done")
        # The reply is everything the owner saw (common.invocation_reply: the text before each
        # Stop-hook block too, not only claude's final `result`); D's driver gives its summary.
        s = {"status": status, "role": rec.get("role"), "session_id": rec.get("session_id"),
             "started_at": rec.get("started_at"), "ended_at": rec.get("ended_at"),
             "reply": rec.get("reply") or rec.get("result")}
        if rec.get("driver"):
            s["driver"] = rec["driver"]
        req["steps"][name] = s
        if name != "audit" and s["reply"]:
            req["replies"].append({"step": name, "text": s["reply"]})
        self.save()
        return s

    def owner_check(self, rid: str, after: str) -> bool:
        """The owner's classifier on the reply of step `after` (stored, so a resumed trial doesn't
        ask again). True when the reply leaves something waiting for the owner."""
        req = self.t["requests"][rid]
        owner = req.setdefault("owner", {})
        if after not in owner:
            reply = req["steps"][after].get("reply")
            owner[after] = common.owner_waiting(reply, self.owner_sessions,
                                                meta={"request": rid, "step": after})
            self.save()
        return bool(owner[after].get("waiting"))

    def answer_loop(self, rid: str, after: str, turn) -> bool:
        """After the reply to step `after`: while it leaves a question or proposal waiting and the
        request has answers left, the owner answers and the turn runs again. Returns True when a
        turn timed out (the request stops there)."""
        req = self.t["requests"][rid]
        while True:
            prev = req["steps"].get(after)
            if prev is None:
                return False
            if prev["status"] == "timeout":
                return True
            if prev["status"] != "done":
                return False
            used = sum(1 for k in req["steps"] if k.startswith("answer"))
            if used >= common.MAX_OWNER_ANSWERS or not self.owner_check(rid, after):
                return False
            name = f"answer{used + 1}"
            self.step(rid, name, lambda: turn(OWNER_ANSWER, prev.get("reply"), name))
            after = name

    def run_request(self, i: int, r: dict) -> None:
        rid, text = r["id"], r["text"]
        if self.no_oughta:
            text = r.get("text_without_oughta") or text
        req = self.t["requests"].get(rid)
        if req and req.get("status") in ("done", "timeout"):
            if self.t.get("snapshots", {}).get(rid) is None and "snapshots" in self.t:
                self.snapshot(rid)
                self.save()
            return
        if self.no_oughta:
            # In place of A-F's "Use oughta for it": the same ask to keep checks, with no tool named,
            # so the comparison measures oughta, not being asked for checks (DESIGN.md "Variant N").
            first = (f"{self.intro} The project is in {posix(self.proj)}. Work only in that folder. "
                     f"{common.KEEP_CHECKED}\n\n{text}")
        else:
            first = (f"{self.intro} The project is in {posix(self.proj)}. Work only in that folder. Use oughta "
                     f"(https://github.com/niemakestuff/oughta) for it; it's installed at {posix(self.bin)}/oughta.exe "
                     f"and on PATH.\n\n{text}")
        if self.variant == "D":
            def turn(t: str, ctx: str | None, step: str) -> dict:
                return self.driver(t, rid, step, ctx)
            self.step(rid, "main", lambda: turn(text, None, "main"))
            self.answer_loop(rid, "main", turn)
        else:
            def bturn(t: str, _ctx: str | None, step: str) -> dict:
                return self.builder(t, rid, step)
            prompt = first if i == 0 else text
            if self.condition == "fresh" and i > 0:
                prompt = first
                if not req:
                    # A new session for this request (kept if the trial resumes mid-request).
                    self.t["builder_session"] = None
                    self.save()
            if self.condition == "compact" and i > 0 and not (req or {}).get("compacted"):
                self.compact(rid)
            self.step(rid, "main", lambda: self.builder(prompt, rid, "main"))
            stopped = self.answer_loop(rid, "main", bturn)
            # B audits after every request; G (F as it's used: work freely, audit now and then)
            # audits once, after the last request.
            audit_now = self.variant == "B" or (self.variant == "G" and i == len(self.requests) - 1)
            if audit_now and not stopped:
                a = self.step(rid, "audit", lambda: self.auditor(rid))
                if a["status"] == "done" or a.get("reply"):
                    fix = ("An independent audit of your checks found this:\n\n"
                           f"{(a.get('reply') or '').strip()}\n\nFix what it found.")
                    f = self.step(rid, "fix", lambda: self.builder(fix, rid, "fix"))
                    if f["status"] != "timeout":
                        self.answer_loop(rid, "fix", bturn)
        req = self.t["requests"][rid]
        req["status"] = "timeout" if any(x["status"] == "timeout" for x in req["steps"].values()) else "done"
        req["ended_at"] = common.now_iso()
        self.snapshot(rid)
        self.save()

    def run(self) -> int:
        self.setup()
        try:
            for i, r in enumerate(self.requests):
                spent = sum(x.get("cost_usd") or 0 for x in common.session_costs(self.dir / "sessions.jsonl"))
                if spent > COST_CAP_USD and not self.t.get("capped"):
                    # One rule for every variant: a trial past the cap stops before its next
                    # request and is recorded as capped (a finding, not scored as complete).
                    self.t["capped"] = {"at": common.now_iso(), "before_request": r.get("id"),
                                        "reason": f"cost ${spent:.2f} > cap ${COST_CAP_USD:.0f}"}
                    self.save()
                if self.t.get("capped"):
                    common.log(f"{self.dir.name}: capped ({self.t['capped']['reason']}), not going on")
                    return 4
                self.run_request(i, r)
        except SessionFailed as e:
            common.log(f"{self.dir.name}: session failed after retries, stopping (re-run to resume): {e}")
            return 3
        # What the agents registered on this machine (scheduled tasks pointing into the run) is
        # recorded and removed, so it doesn't run on beside later trials.
        self.t["machine_registrations"] = common.remove_machine_registrations(self.dir)
        self.t["ended_at"] = common.now_iso()
        # Active time: the sum of the steps' durations (a resumed trial's pause doesn't count).
        spans = [(common.parse_iso(x.get("started_at")), common.parse_iso(x.get("ended_at")))
                 for r in self.t["requests"].values() for x in r["steps"].values()]
        self.t["wall_s"] = round(sum(b - a for a, b in spans if a and b))
        self.save()
        return 0


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("task")
    ap.add_argument("variant", choices=VARIANTS)
    ap.add_argument("model")
    ap.add_argument("rep")
    ap.add_argument("--binary")
    ap.add_argument("--timeout", type=float, default=common.DEFAULT_TIMEOUT_S / 60)
    a = ap.parse_args(argv)
    if not (common.TASKS / a.task / "requests.json").exists():
        print(f"no task {a.task} in {common.TASKS}", file=sys.stderr)
        return 2
    trial = Trial(a.task, a.variant, a.model, a.rep, a.binary, a.timeout)
    if trial.binary is not None and not trial.binary.exists():
        print(f"no binary {trial.binary}", file=sys.stderr)
        return 2
    t0 = time.time()
    with common.TaskLock(a.task), common.RunLock(trial.dir / ".running"):
        code = trial.run()
    common.log(f"{trial.dir.name}: finished with exit {code} in {round((time.time() - t0) / 60, 1)} min")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
