"""Variant E's review command: `oughta lock` runs it (OUGHTA_REVIEW_CMD) with the names of the
oughts it is about to lock. Also the review recipe variant D's review step uses (`review`), so
both variants' reviewers get the same prompt, docs, batches and time.

Usage: review_cmd.py [--project DIR] NAME...

Reviews only those oughts' rigs against their intents and `checked` per `oughta help audit`
("What to check"), changing nothing, and prints its findings as one JSON object on stdout:

    {"findings": [{"ought": "NAME", "kind": "WEAKER THAN INTENT", "evidence": "...", "suggested_fix": "..."}]}

Only real problems are printed: OK findings, and findings about oughts not named, are dropped, so
an empty list means "lock them". Exit 0 with that JSON; exit 1 (message on stderr) when the review
couldn't be done (any batch timed out, failed or gave no findings JSON).

The recipe (`review`): the names are split into batches of at most REVIEW_BATCH oughts (larger
when more than REVIEW_PARALLEL batches would be needed, so at most REVIEW_PARALLEL sessions run at
once), each reviewed by a fresh isolated session (model OUGHTA_BENCH_MODEL, cwd = the project) in
parallel, with the audit and contract docs inline (`common.review_prompt`). Every session, its
format retry included, ends by one deadline: REVIEW_DEADLINE_S from the start, which keeps a
review inside the builder's Bash tool limit (common.BASH_TOOL_TIMEOUT_MS), since `oughta lock`
runs it while the agent's Bash call waits.

Environment: OUGHTA_BENCH_MODEL (required), OUGHTA_BENCH_SESSIONS (the trial's sessions.jsonl,
where the review sessions are logged: a "started" record first, so a review killed with the
builder still has its cost estimated), OUGHTA_BENCH_PROJECT (fallback for --project),
OUGHTA_REVIEW_TIMEOUT (seconds, default REVIEW_DEADLINE_S), OUGHTA_BENCH_LOG (its
oughta-log-review.jsonl sibling gets the reviewers' oughta calls, with actor "review"),
OUGHTA_BENCH_RUN_DIR and OUGHTA_BENCH_REQUEST (the sessions' file changes go to
RUN_DIR/edits.jsonl, role "review").
"""
from __future__ import annotations

import json
import math
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402

REVIEW_BATCH = 6
REVIEW_PARALLEL = 4
# One review, every batch's format retry included. Under the 1200 s Bash limit, with room for
# the lock's own drill cases.
REVIEW_DEADLINE_S = 1000
FORMAT_RETRY_S = 600
MIN_SESSION_S = 60
REVIEW_DOCS = ("audit", "contract")


def find_project(start: Path) -> Path:
    for d in [start, *start.parents]:
        if (d / "oughts").is_dir() or (d / ".oughta").is_dir():
            return d
    return start


def batches(names: list[str]) -> list[list[str]]:
    """At most REVIEW_BATCH names each, unless that needs more than REVIEW_PARALLEL batches."""
    if not names:
        return []
    size = max(REVIEW_BATCH, math.ceil(len(names) / REVIEW_PARALLEL))
    return [names[i:i + size] for i in range(0, len(names), size)]


def docs_block(topics, help_text) -> str:
    """The docs inline in a prompt; help_text(topic) gives `oughta help TOPIC`'s text."""
    return "\n\n".join(f'<doc topic="{t}" command="oughta help {t}">\n{help_text(t)}\n</doc>' for t in topics)


def review(project: Path, model: str, names: list[str], *, docs: str, deadline: float,
           sessions: Path, bench_log: str | None, bin_dir: Path | None = None,
           run_dir: str | Path | None = None, meta: dict | None = None,
           env_unset: tuple[str, ...] = (), actor: str = common.ACTOR_REVIEW) -> dict:
    """Review names' rigs in parallel batches, all ending by deadline (a time.time() value).
    Returns {"findings": the merged non-OK findings, or None when any batch gave none,
    "why": what went wrong (or None), "failed": a session failed after its retries}."""
    groups = batches(names)

    def one(k: int, group: list[str]) -> dict:
        left = deadline - time.time()
        if left < MIN_SESSION_S:
            return {"findings": None, "why": f"batch {k + 1} had no time left"}
        m = {**(meta or {}), "names": group, "batch": k + 1, "batches": len(groups)}
        rec = common.run_session(project, model, common.review_prompt(group, project, docs=docs),
                                 role="review", log_path=sessions, bin_dir=bin_dir, bench_log=bench_log,
                                 timeout=left, env_unset=env_unset, meta=m, track_edits=run_dir, actor=actor)
        if rec.get("failed"):
            return {"findings": None, "why": f"batch {k + 1}'s session failed", "failed": True}
        findings = common.real_findings(common.extract_json(rec.get("result"), "findings"), group)
        left = min(FORMAT_RETRY_S, deadline - time.time())
        if findings is None and not rec.get("timed_out") and rec.get("session_id") and left >= MIN_SESSION_S:
            rec = common.run_session(
                project, model,
                "Your reply didn't end with the findings JSON object. Reply with only that JSON object.",
                role="review", log_path=sessions, bin_dir=bin_dir, bench_log=bench_log, timeout=left,
                resume=rec["session_id"], env_unset=env_unset, meta={**m, "format_retry": True},
                track_edits=run_dir, actor=actor)
            if rec.get("failed"):
                return {"findings": None, "why": f"batch {k + 1}'s session failed", "failed": True}
            findings = common.real_findings(common.extract_json(rec.get("result"), "findings"), group)
        if findings is None:
            why = "timed out" if rec.get("timed_out") else "gave no findings JSON"
            return {"findings": None, "why": f"batch {k + 1} ({', '.join(group)}) {why}"}
        return {"findings": findings, "why": None}

    if not groups:
        return {"findings": [], "why": None, "failed": False}
    if run_dir:
        # The batches share one hook settings file: written once here, not by threads at once.
        common.hook_settings_file(Path(run_dir), Path(project), "review", (meta or {}).get("request"),
                                  (meta or {}).get("step"))
    with ThreadPoolExecutor(max_workers=len(groups)) as ex:
        results = list(ex.map(lambda kg: one(*kg), enumerate(groups)))
    bad = [r["why"] for r in results if r["findings"] is None]
    merged = [f for r in results for f in (r["findings"] or [])]
    return {"findings": None if bad else merged, "why": "; ".join(bad) or None,
            "failed": any(r.get("failed") for r in results)}


def main(argv: list[str]) -> int:
    t0 = time.time()
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    project = None
    names: list[str] = []
    it = iter(argv)
    for a in it:
        if a == "--project":
            project = Path(next(it))
        elif a.startswith("--project="):
            project = Path(a.split("=", 1)[1])
        else:
            names.append(a)
    if project is None:
        env_p = os.environ.get("OUGHTA_BENCH_PROJECT")
        project = Path(env_p) if env_p else find_project(Path.cwd())
    model = os.environ.get("OUGHTA_BENCH_MODEL")
    if not model:
        print("review_cmd: OUGHTA_BENCH_MODEL is not set", file=sys.stderr)
        return 1
    if not names:
        print(json.dumps({"findings": []}))
        return 0
    sessions = Path(os.environ.get("OUGHTA_BENCH_SESSIONS") or project.parent / "sessions.jsonl")
    budget = float(os.environ.get("OUGHTA_REVIEW_TIMEOUT", str(REVIEW_DEADLINE_S)))
    bench_log = os.environ.get("OUGHTA_BENCH_LOG")
    # The reviewers' own oughta calls go to a separate log, so the builder's steps stay its own.
    if bench_log:
        bench_log = str(Path(bench_log).with_name("oughta-log-review.jsonl"))
    # The bin dir is already first on PATH (inherited from the builder session). The docs are
    # read with no bench log: they are the harness's calls, not the builder's or a reviewer's.
    help_env = common.base_env()
    docs = docs_block(REVIEW_DOCS, lambda t: common.oughta(["help", t], project, help_env)["out"].strip())
    common.log(f"review_cmd: reviewing {', '.join(names)}")
    run_dir = os.environ.get("OUGHTA_BENCH_RUN_DIR") or None
    meta = {"request": os.environ.get("OUGHTA_BENCH_REQUEST"), "step": "review"}
    unset = ("OUGHTA_REVIEW_CMD", "OUGHTA_BENCH_RUN_DIR", "OUGHTA_BENCH_REQUEST")
    out = review(project, model, names, docs=docs, deadline=t0 + budget, sessions=sessions,
                 bench_log=bench_log, run_dir=run_dir, meta=meta, env_unset=unset)
    if out["findings"] is None:
        print(f"review_cmd: the review couldn't be done: {out['why']}", file=sys.stderr)
        return 1
    print(json.dumps({"findings": out["findings"]}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
