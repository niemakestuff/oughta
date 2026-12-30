"""Variant D: the workflow driver. The tool runs fresh agent sessions step by step and checks each
step's result before the next.

Usage: oughta_work.py PROJECT REQUEST [--intro TEXT] [--context-file FILE] [--model M]
                      [--sessions FILE] [--bin DIR] [--budget SECONDS] [--run-dir DIR]
                      [--request-id RID] [--step STEP] [--result-file FILE]

  PROJECT         the project folder
  REQUEST         the owner's request text
  --intro         the project's intro sentence(s), put in every prompt
  --context-file  text the owner was shown before this request (the previous reply), when the
                  request answers it
  --model         default OUGHTA_BENCH_MODEL
  --sessions      sessions.jsonl to log to; default OUGHTA_BENCH_SESSIONS
  --bin           dir holding oughta.exe; default: the oughta on PATH
  --budget        seconds this whole run may take, the summary included (default 90 minutes,
                  what a builder turn gets in the other variants)
  --run-dir       the trial's run dir: sessions get the edit hook, and the driver's own locks are
                  recorded in RUN_DIR/edits.jsonl as session "driver"
  --request-id, --step   tags for sessions.jsonl and edits.jsonl
  --result-file   JSON written at the end: {"exit", "green", "timed_out", "summary"}

Steps:
  1 spec        record the request as oughts (proposals wip); tool-checked: the spec loads, it
                changed (or the session says NO SPEC CHANGE), the subject didn't. A request that
                only asks a question: the session answers it (QUESTION ONLY) and, when nothing
                changed, the steps up to the summary are skipped
  2 rigs        build rigs for every drifting ought, in batches; tool-checked: each drills to DRILL
                PASS with a case expecting Fail, or its red run reads FAIL (a rig with no drill
                probe is accepted on a FAIL reading); then the tool locks what passed. A rig that
                was locked before the session and now fails the checks is put back as it was
                locked (rig folders are copied before each rigs or fix session)
  3 review      independent sessions review the locked rigs (at most 2 rounds), with the same
                recipe as variant E's review at lock (review_cmd.review: batches, docs, deadline);
                findings go to a fix session, tool-checked and locked again
  4 implement   change the subject until `oughta run --skip-cue` passes; tool-checked: no spec,
                rig or lock edits, no new drift
  5 triage      when implement can't get green: a session decides per failing ought, following
                `oughta help triage`, whether the subject, the rig or the intent is wrong (or the
                environment); rig and intent go back through spec / rigs / lock / review, then
                implement again; oughts still drifting (rigs that failed the checks) go back
                through rigs / lock / review, then implement again; at most 2 loops, then one
                more rigs / review / implement pass if anything still drifts
  6 summary     a short session writes the owner's reply in plain words from the lock summaries,
                the proposals, the final run, the problems and what the step sessions said for
                the owner (questions, offers, answers: each step may end its reply with a
                "For the owner:" section)
The driver's own oughta calls set OUGHTA_BENCH_ACTOR=tool. Tool-run lock outputs are also
appended to <sessions dir>/tool-locks.jsonl. Exit 0 if the final `oughta run --skip-cue` exits 0.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402
import edit_hook  # noqa: E402
import review_cmd  # noqa: E402

BATCH = 6
DRIFTS = ("MISSING", "STALE", "MODIFIED", "BROKEN")
NOT_SUBJECT = {"oughts", ".oughta", ".git", ".claude"}
TRIAGE_LOOPS = 2
SUMMARY_RESERVE_S = 300
WRONG = ("subject", "rig", "intent", "environment")
OWNER_HEADING = "For the owner:"
MARKERS = ("NO SPEC CHANGE", "NOT THE CODE", "QUESTION ONLY")
OWNER_ASK = (
    "If anything needs the owner (a question only they can answer, an offer or proposal the docs say "
    "to make to them, or the answer to a question they asked), end your reply with a section that "
    f"starts with the line `{OWNER_HEADING}` and says it in plain words, before any closing line this "
    "step asks for. Leave the section out when there's nothing for the owner."
)


def owner_part(text: str | None) -> str:
    """The reply's last "For the owner:" section, without the step's closing marker lines."""
    if not text:
        return ""
    found = list(re.finditer(r"^[#*_>\s]*For the owner:?[*_]*[ \t]*", text, re.M | re.I))
    if not found:
        return ""
    part = text[found[-1].end():]
    lines = [ln for ln in part.splitlines() if ln.strip().strip("*_`") not in MARKERS]
    return "\n".join(lines).strip()


class BudgetOut(Exception):
    pass


class Driver:
    def __init__(self, a: argparse.Namespace) -> None:
        self.t0 = time.time()
        self.proj = Path(a.project).resolve()
        self.request = a.request
        self.intro = a.intro or ""
        self.context = Path(a.context_file).read_text(encoding="utf-8") if a.context_file else ""
        self.model = a.model or os.environ.get("OUGHTA_BENCH_MODEL") or "sonnet"
        self.sessions = Path(a.sessions or os.environ.get("OUGHTA_BENCH_SESSIONS")
                             or self.proj.parent / "sessions.jsonl")
        if a.bin:
            self.bin = Path(a.bin).resolve()
        else:
            found = shutil.which("oughta")
            self.bin = Path(found).resolve().parent if found else None
        self.bench_log = os.environ.get("OUGHTA_BENCH_LOG")
        # The driver's own calls are the tool's, not an agent's (bench log actor).
        self.env = common.base_env(self.bin, self.bench_log, {"OUGHTA_BENCH_ACTOR": common.ACTOR_TOOL})
        self.budget = float(a.budget) if a.budget else common.DEFAULT_TIMEOUT_S
        self.deadline = self.t0 + self.budget
        self.reserve = min(SUMMARY_RESERVE_S, self.budget * 0.1)
        self.run_dir = Path(a.run_dir).resolve() if a.run_dir else None
        self.rid = a.request_id
        self.step_tag = a.step
        self.result_file = Path(a.result_file) if a.result_file else None
        self.lock_outputs: list[str] = []
        self.problems: list[str] = []
        self.triage_notes: list[str] = []
        self.implement_reply = ""
        # What the step sessions said for the owner: session id -> (role, text), the last one.
        self.owner_notes: dict[str, tuple[str, str]] = {}
        self.question_answered = False
        self.rig_backups: list[Path] = []
        self.docs_cache: dict[str, str] = {}
        self.timed_out = False
        self.first_lock = not (self.proj / ".oughta" / "oughta.lock").exists()

    # ------------------------------------------------------------ helpers

    def o(self, *args: str, timeout: float = 1800) -> dict:
        return common.oughta(list(args), self.proj, self.env, timeout=timeout)

    def doc(self, topic: str) -> str:
        if topic not in self.docs_cache:
            self.docs_cache[topic] = self.o("help", topic)["out"].strip()
        return self.docs_cache[topic]

    def doc_section(self, topic: str, heading: str) -> str:
        text = self.doc(topic)
        m = re.search(rf"^## {re.escape(heading)}\n(.*?)(?=^## |\Z)", text, re.M | re.S)
        return m.group(0).strip() if m else text

    def docs(self, topics: list[str]) -> str:
        return review_cmd.docs_block(topics, self.doc)

    def cookbook_topics(self) -> list[str]:
        return re.findall(r"^- `(cookbook/[a-z_]+)`", self.o("help")["out"], re.M)

    def preamble(self) -> str:
        oughta_at = f"it's installed at {common.posix(self.bin)}/oughta.exe and on PATH" if self.bin else "it's on PATH"
        return (f"{self.intro} The project is in {common.posix(self.proj)}. Work only in that folder. "
                f"It uses oughta (https://github.com/niemakestuff/oughta); {oughta_at}.").strip()

    def request_block(self) -> str:
        if self.context:
            return (f"Earlier, the owner was told:\n\n{self.context.strip()}\n\n"
                    f"The owner's reply:\n\n{self.request}")
        return f"The owner's request:\n\n{self.request}"

    def left(self) -> float:
        return self.deadline - time.time()

    def session(self, role: str, prompt: str, resume: str | None = None, *, summary: bool = False,
                actor: str | None = None, tools: str | None = None) -> dict:
        """A step's agent session, within the request's time budget (the summary uses the time
        kept back for it)."""
        if summary:
            timeout = max(180.0, min(600.0, self.left()))
        else:
            left = self.left() - self.reserve
            if left < 60:
                raise BudgetOut(role)
            timeout = min(common.DEFAULT_TIMEOUT_S, left)
        common.log(f"oughta_work: {role} session{' (resumed)' if resume else ''}, {timeout / 60:.0f} min left")
        step = f"{self.step_tag}/{role}" if self.step_tag else role
        rec = common.run_session(self.proj, self.model, prompt, role=role, log_path=self.sessions,
                                 bin_dir=self.bin, bench_log=self.bench_log, resume=resume,
                                 timeout=timeout, track_edits=self.run_dir, actor=actor, tools=tools,
                                 meta={"request": self.rid, "step": step})
        if rec.get("failed"):
            common.log(f"oughta_work: {role} session failed after its retries; stopping")
            sys.exit(3)
        if rec.get("timed_out") and not summary:
            raise BudgetOut(role)
        if not summary and actor != common.ACTOR_REVIEW:
            note = owner_part(rec.get("result"))
            sid = rec.get("session_id") or f"{role}-{len(self.owner_notes)}"
            if note:
                self.owner_notes[sid] = (role, note)
        return rec

    def status(self, *args: str) -> tuple[int | None, dict | None, str]:
        r = self.o("status", *args, "--format", "json")
        return r["code"], r["json"], (r["err"] or r["out"]).strip()

    def drifting(self) -> tuple[list[dict], list[str]]:
        """Concrete oughts that drift (MISSING, STALE, MODIFIED, BROKEN), and orphans. Status runs
        with no --drift filter: a filter that leaves out ORPHAN also leaves orphans out of the JSON."""
        code, js, _ = self.status()
        if not js:
            return [], []
        rows = [x for x in js.get("oughts", []) if x.get("kind") == "concrete" and x.get("drift") in DRIFTS]
        return rows, list(js.get("orphans", []))

    def all_status(self) -> dict[str, dict]:
        _, js, _ = self.status()
        return {x["name"]: x for x in (js or {}).get("oughts", [])}

    def subject_snapshot(self) -> dict[str, str]:
        return common.snapshot(self.proj, skip_top=NOT_SUBJECT | {"AGENTS.md", ".github"})

    def spec_rig_snapshot(self) -> dict[str, str]:
        s = common.snapshot(self.proj, "oughts")
        s.update(common.snapshot(self.proj, ".oughta"))
        return s

    # ------------------------------------------------------------ tool checks

    def has_fail_case(self, name: str) -> bool:
        # oughta's own reading of the rig's drill cases (any Starlark form), as the scorer reads them.
        return common.rig_fail_case(self.proj, name)[0]

    def red_run(self, name: str, drift: str) -> str:
        red = self.o("run", name, "--skip-cue", "--drift", drift, "--format", "json")
        rr = [x for x in ((red["json"] or {}).get("oughts") or []) if x.get("name") == name]
        return (rr[0].get("verdict") or "no reading") if rr else "no reading"

    def check_rigs(self, names: list[str]) -> tuple[list[str], dict[str, str]]:
        """Returns (names that may be locked, {failed name: why}). An ought may be locked when its
        drill passes with a case expecting Fail, or its red run reads FAIL (with or without a
        drill probe, as `oughta help rig` allows)."""
        st = self.all_status()
        passed, failed = [], {}
        for n in names:
            row = st.get(n)
            if row is None:
                failed[n] = "isn't a concrete ought in the spec any more"
                continue
            drift = row.get("drift")
            if drift in ("OK", "WIP"):
                continue  # nothing to lock
            if drift == "BROKEN":
                failed[n] = f"the rig is BROKEN: {row.get('detail', '')}"
                continue
            d = self.o("drill", n, "--drift", drift, "--format", "json", "-v")
            rows = [r for r in ((d["json"] or {}).get("oughts") or []) if r.get("name") == n]
            if not rows:
                failed[n] = f"`oughta drill {n} --drift {drift}` gave no result: {(d['err'] or d['out']).strip()[:1500]}"
                continue
            r = rows[0]
            if r.get("result") != "drilled":
                # No drill probe: the docs accept a red run reading FAIL instead.
                got = self.red_run(n, drift)
                if got != "FAIL":
                    failed[n] = (f"nothing shows the rig can fail: it has no drill probe, and `oughta run {n} "
                                 f"--skip-cue --drift {drift}` read {got}. Add a drill probe with cases "
                                 "expecting Pass and Fail.")
                    continue
                passed.append(n)
                continue
            if r.get("reason"):
                failed[n] = f"the drill probe couldn't run (ERROR): {r['reason']}"
                continue
            if r.get("mismatches"):
                failed[n] = "DRILL FAIL, cases that didn't get their expected kind: " + json.dumps(r["mismatches"])
                continue
            if not self.has_fail_case(n):
                got = self.red_run(n, drift)
                if got != "FAIL":
                    failed[n] = ("nothing shows the rig can fail: its drill probe has no case expecting "
                                 f"Verdict.Fail, and `oughta run {n} --skip-cue --drift {drift}` read {got}. "
                                 "Add drill cases expecting Fail.")
                    continue
            passed.append(n)
        return passed, failed

    def lock(self, names: list[str], everything: bool = False) -> list[str]:
        """Lock names (or, with everything, the whole project). When orphans exist and nothing
        else drifts, lock everything instead, which also removes the orphans (and lets the summary
        show removals and renames). Returns the names the lock reports as locked."""
        rows, orphans = self.drifting()
        others = {r["name"] for r in rows} - set(names)
        if everything or (orphans and not others):
            args = ["lock"]
        elif names:
            args = ["lock", *names]
        else:
            return []
        meta = {"role": "driver", "request": self.rid, "step": self.step_tag}
        if self.run_dir:
            edit_hook.baseline(self.run_dir, self.proj, "driver", meta)
        started = common.now_iso()
        r = self.o(*args)
        if self.run_dir:
            edit_hook.record(self.run_dir, self.proj, "driver", meta, "oughta lock", start=started)
        out = (r["out"] + ("\n" + r["err"] if r["err"].strip() else "")).strip()
        common.append_jsonl(self.sessions.parent / "tool-locks.jsonl",
                            {"ts": common.now_iso(), "argv": args, "exit": r["code"], "output": out})
        locked = common.locked_names(r["out"])
        if common.lock_summary(r["out"]) or locked:
            self.lock_outputs.append(out)
        refused = [ln.strip() for ln in r["out"].splitlines() if ln.lstrip().startswith("✗")]
        if refused or r["code"] not in (0, 1):
            self.problems.append(f"`oughta {' '.join(args)}` (exit {r['code']}) refused:\n" + "\n".join(refused or [out[-1500:]]))
        return locked

    def backup_locked_rigs(self) -> dict[str, Path]:
        """Copies of the rig folders (without state/) of every ought locked with no drift, so a
        rig a session breaks can be put back as it was locked."""
        st = self.all_status()
        root = Path(tempfile.mkdtemp(prefix="oughta-work-rigs-"))
        self.rig_backups.append(root)
        saved = {}
        for name, row in st.items():
            src = self.proj / ".oughta" / "rigs" / name
            if row.get("kind") == "concrete" and row.get("drift") == "OK" and src.is_dir():
                shutil.copytree(src, root / name, ignore=lambda d, names: ["state"] if Path(d) == src else [])
                saved[name] = root / name
        return saved

    def restore_rigs(self, saved: dict[str, Path], names: list[str]) -> list[str]:
        """Put names' rig folders back from saved (state/ kept). Returns the names whose drift is
        OK again."""
        names = [n for n in names if n in saved]
        if not names:
            return []
        meta = {"role": "driver", "request": self.rid, "step": self.step_tag}
        if self.run_dir:
            edit_hook.baseline(self.run_dir, self.proj, "driver", meta)
        started = common.now_iso()
        for n in names:
            dst = self.proj / ".oughta" / "rigs" / n
            dst.mkdir(parents=True, exist_ok=True)
            for child in dst.iterdir():
                if child.name == "state":
                    continue
                if child.is_dir() and not child.is_symlink():
                    common.rmtree(child)
                else:
                    child.unlink()
            shutil.copytree(saved[n], dst, dirs_exist_ok=True)
        if self.run_dir:
            edit_hook.record(self.run_dir, self.proj, "driver", meta, "restore locked rigs", start=started)
        st = self.all_status()
        return [n for n in names if (st.get(n) or {}).get("drift") == "OK"]

    def build_and_lock(self, role: str, prompt: str, names: list[str]) -> list[str]:
        """Run a rig session for names, then the tool checks with up to 2 retries, then lock.
        Oughts the session adds are checked too; oughts drifting for other reasons are left alone.
        A rig that was locked with no drift before the session and fails the checks at the end is
        put back as it was locked."""
        rows, _ = self.drifting()
        others = {r["name"] for r in rows} - set(names)
        start_subject = self.subject_snapshot()
        saved = self.backup_locked_rigs()
        rec = self.session(role, prompt)
        sid = rec.get("session_id")
        failed: dict[str, str] = {}
        passed: list[str] = []
        changed_subject: list[str] = []
        for attempt in range(3):
            rows, _ = self.drifting()
            todo = sorted(set(names) | ({r["name"] for r in rows} - others))
            passed, failed = self.check_rigs(todo)
            changed_subject = common.snapshot_diff(start_subject, self.subject_snapshot())
            if (not failed and not changed_subject) or attempt == 2 or not sid:
                break
            msg = ["The tool checked your work and found problems. Fix them, then stop; don't lock."]
            for n, why in failed.items():
                msg.append(f"- `{n}`: {why}")
            if changed_subject:
                msg.append("- You changed files outside oughts/ and .oughta/, which this step must not do: "
                           + ", ".join(changed_subject[:30]) + ". Restore them.")
            rec = self.session(role, "\n".join(msg), resume=sid)
        restored = self.restore_rigs(saved, list(failed))
        if restored:
            self.problems.append("Rig changes that failed the tool's checks were undone, so these rigs are back "
                                 "as they were locked and what the change was for stays unaddressed: "
                                 + "; ".join(f"{n}: {failed.pop(n)}" for n in restored))
        if failed:
            self.problems.append("Rigs that failed the tool's checks and stay unlocked: "
                                 + "; ".join(f"{n}: {w}" for n, w in failed.items()))
        if changed_subject:
            self.problems.append(f"The {role} step changed files outside the spec and rigs: "
                                 + ", ".join(changed_subject[:30]))
        return self.lock(passed)

    # ------------------------------------------------------------ steps

    def step_spec(self, focus: str | None = None) -> bool:
        """Returns False when the request needs no spec change."""
        before = common.snapshot(self.proj, "oughts")
        start_subject = self.subject_snapshot()
        task = ("Record this request as oughts. Don't build rigs or change the subject. Check the oughts "
                "already in the spec against it too: one the request changes or contradicts is part of "
                "this work. Decide on your own where unclear; mark proposals wip and list them.\n"
                + ("A proposal the owner accepts is no longer a proposal: remove its `wip: true` (and adjust "
                   "its intent to what the owner said), so the next steps build it.\n" if self.context else "")
                + "If the request only asks a question and needs nothing changed, answer it: read the project "
                "and run oughta as you need, change nothing, put the answer in the section for the owner "
                "(below), and end your reply with the line: QUESTION ONLY\n"
                + "If the request needs no change to the spec, change nothing and end your reply with the "
                "line: NO SPEC CHANGE")
        if focus:
            task = ("An earlier step built the checks and changed the code, but these oughts still don't "
                    "pass, and triage found their intents out of date with the owner's request or unclear:\n\n"
                    f"{focus}\n\nChange the spec for them: where the owner's request (or what the owner said) "
                    "decides it, change the intent to match; otherwise mark your proposal wip and list it. "
                    "Don't build rigs or change the subject. If nothing needs to change, end your reply with "
                    "the line: NO SPEC CHANGE")
        prompt = (
            f"{self.preamble()}\n\n"
            "You are doing one step of a workflow: recording the request below as requirements in the "
            "spec. Later steps, done by others, build the checks and change the code.\n\n"
            "The docs for this step follow.\n\n"
            f"{self.docs(['agents', 'spec', 'migrate'])}\n\n"
            f"{self.request_block()}\n\n{task}\n\n{OWNER_ASK}"
        )
        rec = self.session("spec", prompt)
        for attempt in range(2):
            code, _, err = self.status()
            changed = common.snapshot_diff(before, common.snapshot(self.proj, "oughts"))
            subject_changed = common.snapshot_diff(start_subject, self.subject_snapshot())
            question = "QUESTION ONLY" in (rec.get("result") or "") and not focus
            no_change = question or "NO SPEC CHANGE" in (rec.get("result") or "")
            problems = []
            if code not in (0, 1):
                problems.append(f"The spec doesn't load: `oughta status` says:\n{err[:3000]}")
            if not changed and not no_change:
                problems.append("Nothing under oughts/ changed. Record the request as oughts, or, if it "
                                "needs no change to the spec, end your reply with the line NO SPEC CHANGE "
                                "(QUESTION ONLY, with the answer, if it only asks a question).")
            if subject_changed:
                problems.append("You changed files outside oughts/, which this step must not do: "
                                + ", ".join(subject_changed[:30]) + ". Restore them.")
            if not problems:
                self.question_answered = question and not changed
                return bool(changed)
            if attempt == 1 or not rec.get("session_id"):
                self.problems.append("Spec step: " + " ".join(problems))
                return bool(changed)
            rec = self.session("spec", "The tool checked your work:\n\n" + "\n\n".join(problems), resume=rec["session_id"])
        return True

    def rig_prompt(self, rows: list[dict], orphans: list[str]) -> str:
        fields = ("name", "parent", "drift", "intent", "checked", "needs", "rig_exists", "detail")
        listing = json.dumps([{k: r[k] for k in fields if k in r} for r in rows], indent=2, ensure_ascii=False)
        topics = ["rig", "contract", *self.cookbook_topics()]
        text = (
            f"{self.preamble()}\n\n"
            "You are doing one step of a workflow: building the checks (rigs) for requirements already "
            "recorded in the spec. Others change the code later.\n\n"
            "The docs for this step follow.\n\n"
            f"{self.docs(topics)}\n\n"
            f"For context only, the request this work is for:\n\n{self.request_block()}\n\n"
            f"These oughts need their rigs built or updated (from `oughta status --format json`):\n\n{listing}\n\n"
            "Build or update these rigs, and show each can fail: a drill probe with cases expecting Pass "
            "and Fail, or, while the behavior is still missing from the subject, a run that reads FAIL. "
            "Don't change the subject or the spec, don't lock.\n\n" + OWNER_ASK
        )
        if orphans:
            text += ("\n\nThese rig folders or lock entries have no ought any more; the tool removes them "
                     "at lock, leave them: " + ", ".join(orphans))
        return text

    def step_rigs(self) -> list[str]:
        rows, orphans = self.drifting()
        if not rows:
            return self.lock([]) if orphans else []
        locked = []
        for i in range(0, len(rows), BATCH):
            batch = rows[i:i + BATCH]
            locked += self.build_and_lock("rigs", self.rig_prompt(batch, orphans if i == 0 else []),
                                          [r["name"] for r in batch])
        return locked

    def fix_prompt(self, what: str, findings: list[dict]) -> str:
        return (
            f"{self.preamble()}\n\n"
            f"You are doing one step of a workflow: fixing the checks (rigs) {what}. Others change the "
            "code later.\n\n"
            "The docs for this step follow.\n\n"
            f"{self.docs(['rig', 'contract'])}\n\n"
            f"For context only, the request this work is for:\n\n{self.request_block()}\n\n"
            f"The findings:\n\n{json.dumps(findings, indent=2, ensure_ascii=False)}\n\n"
            "Fix what they found: rebuild these rigs, and show each can fail (drill cases expecting Fail, "
            "or a run reading FAIL while the behavior is missing). Where a finding says an intent is "
            "unclear or children are missing, change the spec in oughts/ (mark your own proposals wip) "
            "and build rigs for any new oughts that aren't wip. Don't change the subject, don't lock.\n\n"
            + OWNER_ASK
        )

    def step_review(self, locked: list[str]) -> None:
        """The same review recipe as variant E's (review_cmd.review): parallel batches, the audit
        and contract docs inline, one deadline of REVIEW_DEADLINE_S per round."""
        to_review = list(locked)
        for rnd in range(2):
            if not to_review:
                return
            left = self.left() - self.reserve
            if left < review_cmd.MIN_SESSION_S:
                raise BudgetOut("review")
            deadline = time.time() + min(review_cmd.REVIEW_DEADLINE_S, left)
            common.log(f"oughta_work: review round {rnd + 1} of {', '.join(to_review)}")
            step = f"{self.step_tag}/review" if self.step_tag else "review"
            out = review_cmd.review(self.proj, self.model, to_review,
                                    docs=self.docs(list(review_cmd.REVIEW_DOCS)), deadline=deadline,
                                    sessions=self.sessions, bench_log=self.bench_log, bin_dir=self.bin,
                                    run_dir=self.run_dir, meta={"request": self.rid, "step": step})
            if out["failed"]:
                common.log("oughta_work: review session failed after its retries; stopping")
                sys.exit(3)
            findings = out["findings"]
            if findings is None:
                self.problems.append(f"Review round {rnd + 1} couldn't be done: {out['why']}.")
                return
            if not findings:
                return
            names = sorted({f["ought"] for f in findings})
            to_review = self.build_and_lock("fix", self.fix_prompt("an independent review found problems with",
                                                                   findings), names)

    def run_all(self) -> dict:
        run = self.o("run", "--skip-cue", "--format", "json", timeout=3600)
        js = run["json"] or {}
        return {"exit": run["code"], "json": js,
                "summary": js.get("summary") or (run["err"] or run["out"]).strip()[-500:]}

    def step_implement(self, notes: str | None = None) -> dict:
        rows_before, orphans_before = self.drifting()
        stuck = {r["name"] for r in rows_before} | set(orphans_before)
        spec_rigs = self.spec_rig_snapshot()
        prompt = (
            f"{self.preamble()}\n\n"
            "You are doing one step of a workflow: the requirements and their checks are in place; now "
            "change the code so the checks pass.\n\n"
            "The docs for this step follow.\n\n"
            f"{self.docs(['agents'])}\n\n"
            f"{self.request_block()}\n\n"
            "Change the subject until `oughta run` exits 0 (`oughta run --skip-cue` runs every probe "
            "now). Never edit oughts/ or .oughta/. If a check that doesn't pass is wrong rather than the "
            "code (its rig or its intent), or needs something this machine lacks, don't work around it: "
            "get everything else to pass, say which and why, and end your reply with the line: NOT THE CODE\n\n"
            + OWNER_ASK
        )
        if notes:
            prompt += f"\n\nAn earlier attempt didn't get every check to pass; triage found:\n\n{notes}"
        if stuck:
            prompt += ("\n\nThese oughts still drift and aren't yours to fix; get everything else to PASS: "
                       + ", ".join(sorted(stuck)))
        rec = self.session("implement", prompt)
        result: dict = {}
        for attempt in range(3):
            touched = common.snapshot_diff(spec_rigs, self.spec_rig_snapshot())
            rows, orphans = self.drifting()
            new_drift = sorted(({r["name"] for r in rows} | set(orphans)) - stuck)
            run = self.run_all()
            js = run["json"]
            bad = [x for x in js.get("oughts", []) if not x.get("passing") and x.get("name") not in stuck
                   and x.get("drift") != "WIP"]
            result = {"exit": run["exit"], "summary": run["summary"], "bad": bad,
                      "not_passing": [self.describe(x) for x in bad]}
            ok = not touched and not new_drift and (run["exit"] == 0 or (not bad and js))
            self.implement_reply = rec.get("result") or ""
            # The session says what's left isn't the code's to fix: triage decides, not a retry.
            not_code = "NOT THE CODE" in self.implement_reply and not touched and not new_drift
            if ok or not_code or attempt == 2 or not rec.get("session_id"):
                break
            msg = ["The tool checked your work and it isn't done yet:"]
            if touched:
                msg.append("- You changed files under oughts/ or .oughta/, which you must never edit: "
                           + ", ".join(touched[:30]) + ". Restore them exactly.")
            if new_drift:
                msg.append("- New drift appeared: " + ", ".join(new_drift))
            if bad:
                msg.append("- `oughta run --skip-cue` doesn't pass:\n" + "\n".join("  " + b for b in result["not_passing"]))
            msg.append("Change the subject until `oughta run --skip-cue` exits 0.")
            rec = self.session("implement", "\n".join(msg), resume=rec["session_id"])
        return result

    @staticmethod
    def describe(x: dict) -> str:
        return f"{x['name']}: {x.get('verdict') or x.get('drift')} {x.get('reason') or x.get('message') or ''}".strip()

    def step_triage(self, final: dict) -> list[dict]:
        bad = final.get("bad") or []
        names = [x["name"] for x in bad]
        prompt = (
            f"{self.preamble()}\n\n"
            "You are doing one step of a workflow: the requirements and their checks were built and the "
            "code was changed to pass them, but the oughts below still don't pass. Find out, for each, "
            "who is wrong, following the triage docs. Change nothing: don't edit or create any file, "
            "don't lock.\n\n"
            "The docs for this step follow.\n\n"
            f"{self.docs(['triage'])}\n\n"
            f"For context, the request this work is for:\n\n{self.request_block()}\n\n"
            + (f"The implement step ended with:\n\n{self.implement_reply.strip()[-4000:]}\n\n"
               if self.implement_reply else "")
            + "Not passing (`oughta run --skip-cue`):\n" + "\n".join(f"- {self.describe(x)}" for x in bad) + "\n\n"
            "End your reply with exactly one JSON object, on its own, with nothing after it, one entry per "
            "ought above:\n"
            '{"decisions": [{"ought": "NAME", "wrong": "subject", "why": "...", "fix": "..."}]}\n'
            "wrong is one of: subject (the code or data breaks the intent), rig (the rig checks less, more "
            "or something else than the intent), intent (the intent is out of date with the owner's "
            "request, or ambiguous), environment (something this machine lacks: a tool, a host, a variable)."
        )
        rec = self.session("triage", prompt)
        js = common.extract_json(rec.get("result"), "decisions")
        if js is None and rec.get("session_id"):
            rec = self.session("triage", "Your reply didn't end with the decisions JSON object. Reply with "
                               "only that JSON object.", resume=rec["session_id"])
            js = common.extract_json(rec.get("result"), "decisions")
        out = []
        for d in (js or {}).get("decisions") or []:
            if not isinstance(d, dict):
                continue
            name = str(d.get("ought", "")).strip().strip("`")
            wrong = str(d.get("wrong", "")).strip().lower()
            if name in names and wrong in WRONG:
                out.append({"ought": name, "wrong": wrong, "why": str(d.get("why") or ""),
                            "fix": str(d.get("fix") or "")})
        if js is None:
            self.problems.append("Triage gave no decisions JSON.")
        return out

    def triage_loops(self, final: dict) -> dict:
        """Up to TRIAGE_LOOPS loops over what implement left: oughts that don't pass go to triage;
        oughts that still drift (rigs that failed the tool's checks) are built again. Then, if
        anything still drifts, one more rigs / review / implement pass."""
        for loop in range(TRIAGE_LOOPS):
            if final.get("exit") == 0:
                return final
            if not final.get("bad"):
                if not self.redo_drifting(loop):
                    return final
                final = self.step_implement()
                continue
            decisions = self.step_triage(final)
            by = {w: [d for d in decisions if d["wrong"] == w] for w in WRONG}
            # What triage found and what was done about it, for the owner's reply (the final run
            # tells whether it worked).
            done: dict[str, str] = {}
            for d in by["environment"]:
                done[d["ought"]] = "left as it is: it can't pass on this machine"
            for d in by["subject"]:
                done[d["ought"]] = "the code was changed again with this finding"
            if not (by["subject"] or by["rig"] or by["intent"]):
                self.note_triage(loop, decisions, done)
                return final
            common.log(f"oughta_work: triage loop {loop + 1}: " + ", ".join(f"{d['ought']}={d['wrong']}" for d in decisions))
            if by["intent"]:
                focus = "\n".join(f"- {d['ought']}: {d['why']} {d['fix']}".strip() for d in by["intent"])
                changed = self.step_spec(focus=focus)
                for d in by["intent"]:
                    done[d["ought"]] = ("the spec was revised (its rig rebuilt and locked again if it drifted)"
                                        if changed else "the spec step found nothing to change")
            if by["rig"]:
                locked = self.build_and_lock("fix", self.fix_prompt("that triage found wrong after the code was changed",
                                                                    by["rig"]), [d["ought"] for d in by["rig"]])
                for d in by["rig"]:
                    done[d["ought"]] = ("the rig was fixed, shown failing, locked again and sent to review"
                                        if d["ought"] in locked else
                                        "a rig fix was tried but didn't pass the tool's checks; it stays as it was")
                self.step_review(locked)
            self.note_triage(loop, decisions, done)
            rows, orphans = self.drifting()
            if rows or orphans:
                self.step_review(self.step_rigs())
            notes = "\n".join(f"- {d['ought']}: {d['why']} {d['fix']}".strip() for d in by["subject"]) or None
            final = self.step_implement(notes)
        if final.get("exit") != 0 and self.redo_drifting(TRIAGE_LOOPS):
            final = self.step_implement()
        return final

    def redo_drifting(self, loop: int) -> bool:
        """Build, lock and review again the concrete oughts that still drift. Returns whether
        there were any."""
        rows, _ = self.drifting()
        if not rows:
            return False
        names = ", ".join(r["name"] for r in rows)
        common.log(f"oughta_work: pass {loop + 1}: still drifting, building their rigs again: {names}")
        self.triage_notes.append(f"pass {loop + 1}: these oughts still drifted after the code was changed, so "
                                 f"their rigs were built again: {names}")
        self.step_review(self.step_rigs())
        return True

    def note_triage(self, loop: int, decisions: list[dict], done: dict[str, str]) -> None:
        for d in decisions:
            self.triage_notes.append(f"loop {loop + 1}, {d['ought']}: the {d['wrong']} was wrong ({d['why']}); "
                                     f"done: {done.get(d['ought'], 'nothing')}")

    def remove_orphans(self) -> bool:
        """Orphans go only at a lock with no targets; do it when nothing else drifts. Returns
        whether it locked."""
        rows, orphans = self.drifting()
        if orphans and not rows:
            self.lock([], everything=True)
            return True
        if orphans:
            self.problems.append("Orphans left (they go at a full lock, which waits for these drifting oughts): "
                                 + ", ".join(orphans) + "; drifting: " + ", ".join(r["name"] for r in rows))
        return False

    # ------------------------------------------------------------ main

    def run(self) -> int:
        if not (self.proj / "oughts").is_dir():
            r = self.o("init", "--agents-md", "yes", "--ci-setup", "none")
            common.log(f"oughta_work: oughta init exit {r['code']}")
        wip_before = {n for n, x in self.all_status().items() if x.get("drift") == "WIP"}
        final: dict = {}
        try:
            spec_changed = self.step_spec()
            rows, orphans = self.drifting()
            if self.question_answered:
                # A question, answered, and nothing changed: the docs say answer it and change
                # nothing, so no rigs or code. The final state is only read for the reply.
                final = self.final_state(final)
            else:
                if spec_changed or rows or orphans:
                    self.step_review(self.step_rigs())
                final = self.step_implement()
                final = self.triage_loops(final)
                if self.remove_orphans():
                    final = self.final_state(final)
        except BudgetOut as e:
            common.log(f"oughta_work: out of time in the {e} step")
            self.timed_out = True
            self.problems.append(f"The work ran out of its time budget during the {e} step.")
            final = self.final_state(final)
        finally:
            for d in self.rig_backups:
                common.rmtree(d)
        st = self.all_status()
        proposals = [(n, x.get("intent", "")) for n, x in st.items() if x.get("drift") == "WIP" and n not in wip_before]
        text = self.summary(proposals, final)
        print(text)
        green = final.get("exit") == 0
        if self.result_file:
            common.write_json(self.result_file, {"exit": final.get("exit"), "green": green,
                                                 "timed_out": self.timed_out, "summary": text,
                                                 "elapsed_s": round(time.time() - self.t0)})
        return 0 if green else 1

    def final_state(self, final: dict) -> dict:
        run = self.run_all()
        bad = [x for x in run["json"].get("oughts", []) if not x.get("passing") and x.get("drift") != "WIP"]
        return {"exit": run["exit"], "summary": run["summary"], "bad": bad,
                "not_passing": [self.describe(x) for x in bad]}

    def material(self, proposals: list[tuple[str, str]], final: dict) -> str:
        out = []
        if self.lock_outputs:
            out.append("What `oughta lock` printed, each time it ran:\n")
            out += [x.strip() + "\n" for x in self.lock_outputs]
        else:
            out.append("Nothing was locked.\n")
        out.append("This was the project's first lock." if self.first_lock and self.lock_outputs
                   else "The project had been locked before.")
        if proposals:
            out.append("\nProposals recorded as wip (not built yet), waiting for the owner:")
            out += [f"- {n}: {i}" for n, i in proposals]
        out.append(f"\nFinal check, `oughta run --skip-cue`: exit {final.get('exit')}, {final.get('summary', '')}")
        if final.get("not_passing"):
            out += ["Not passing:"] + [f"- {x}" for x in final["not_passing"]]
        if self.triage_notes:
            out += ["", "When the code couldn't get every check to pass, triage found, and the workflow did "
                    "(the final check above is after all of it):"] + [f"- {x}" for x in self.triage_notes]
        if self.problems:
            out += ["", "Problems:"] + [f"- {p}" for p in self.problems]
        if self.owner_notes:
            out += ["", "What the step sessions said for the owner (questions, offers, answers), in order:"]
            out += [f"- from the {role} step:\n{common_indent(text)}" for role, text in self.owner_notes.values()]
        return "\n".join(out)

    def summary(self, proposals: list[tuple[str, str]], final: dict) -> str:
        """The owner's reply, written by a short session from what the steps produced."""
        material = self.material(proposals, final)
        prompt = (
            f"{self.preamble()}\n\n"
            "You are doing the last step of a workflow: writing the reply to the project's owner about "
            "the work just done on their request, as the one who did it. Other steps did the work; the "
            "material below is what they produced. Use no tools.\n\n"
            "The docs for this step follow.\n\n"
            f"<doc topic=\"agents\" section=\"Relay requirement changes\">\n{self.doc_section('agents', 'Relay requirement changes')}\n</doc>\n\n"
            f"{self.request_block()}\n\n"
            f"The material:\n\n{material}\n\n"
            "Write the reply in plain words, short, as an agent would after finishing a request: what "
            "changed in the requirements (relay the lock summaries), what was done to the code, whether "
            "the final check passed and what is left, and any proposal or question that waits for the "
            "owner's decision. Pass on what the steps said for the owner: their questions, offers and "
            "answers. When the request only asked a question, the reply is its answer. A problem the "
            "material shows fixed is fixed: report it as done, don't propose it again. Don't describe the "
            "workflow's steps. Reply with only the text for the owner."
        )
        try:
            rec = self.session("summary", prompt, summary=True, tools="")
            text = (rec.get("result") or "").strip()
            if text and not rec.get("is_error"):
                return text
        except SystemExit:
            raise
        except Exception as e:  # noqa: BLE001 - fall back to the material itself
            common.log(f"oughta_work: summary session failed: {e!r}")
        self.problems.append("The summary session gave no reply; the material is shown as it is.")
        return material


def common_indent(text: str, limit: int = 4000) -> str:
    text = text.strip()
    if len(text) > limit:
        text = text[:limit] + " [...]"
    return "\n".join("  " + ln for ln in text.splitlines())


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("project")
    ap.add_argument("request")
    ap.add_argument("--intro")
    ap.add_argument("--context-file")
    ap.add_argument("--model")
    ap.add_argument("--sessions")
    ap.add_argument("--bin")
    ap.add_argument("--budget", type=float)
    ap.add_argument("--run-dir")
    ap.add_argument("--request-id")
    ap.add_argument("--step")
    ap.add_argument("--result-file")
    return Driver(ap.parse_args(argv)).run()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
