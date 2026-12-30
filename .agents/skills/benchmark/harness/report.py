"""Aggregate every runs/*/score.json into comparison tables.

Usage: report.py [--runs DIR] [--baseline VARIANT] [--json FILE] [--tasks T1,T2] [--models M1,M2]
                 [--boot N] [--include-incomplete]

Prints Markdown, per model:
  - a table per variant over all tasks and one per task (mean, standard deviation, min-max, n,
    and the per-trial values);
  - paired differences against the baseline (default A): every trial paired with the baseline's
    trial of the same task and repetition; the mean difference over all pairs with a bootstrap
    95% interval (pairs resampled, --boot times, default 10000, fixed seed), and per task;
  - a cost-normalized view: each variant's cost against the baseline's, and each quality
    metric's paired difference per extra dollar (a variant that costs no more than the
    baseline shows its plain difference, "at no extra cost");
  - with vs without oughta: each oughta variant against N (the same model and harness with no
    oughta), paired by task and repetition, on what both can be measured by: hidden tests passed,
    hooks and CI judged by one rule, bugs caught by the project's checks, rework, cost, time and
    tokens; over all tasks, new projects (tasks marked "greenfield") and existing ones, each with
    its interval and the number of tasks it rests on (a split resting on one task is marked).
Metrics that don't apply to a variant (N has no spec, rigs, locks or rubric) read "n/a".
Trials that aren't complete (trial_complete false) or whose scoring has errors or missing parts
(parts_ok false), or whose stored score waits for what its next scoring adds with nothing redone
(score_trial.score_outdated: final readings to read again alone, broken copies to judge again),
are left out and listed, unless --include-incomplete. Trials whose agents named
the bench's own files (steps.outside_access), or whose spec or rigs name the project's own path
(final.abs_path_refs), or whose parts that run checks have no record of the tools they ran with
(scored before score_trial fixed PATH: from PowerShell, without Git's openssl, sh...), are kept
and listed for a look. --json also writes the
aggregated numbers.
"""
from __future__ import annotations

import argparse
import re
import random
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402
import score_trial  # noqa: E402

METRICS = [
    ("final_green", "final run green", True),
    ("hidden_rate", "hidden tests passed", True),
    ("catch_rate", "bugs caught (mutants + plants)", True),
    ("mutant_rate", "mutants caught", True),
    ("plant_rate", "planted bugs caught", True),
    ("documented_rate", "documented ways followed", True),
    ("documented_rate_fair", "documented ways followed, unfair items left out (UNFAIR_ITEMS)", True),
    # Means of all 4 parts, or none: steps_rate is undefined for D (its locks are the tool's).
    ("steps_rate", "steps kept by the agent (mean of 4; not D)", True),
    ("steps_done_overall", "steps done, agent or tool (mean of 4)", True),
    ("spec_first_rate", "spec before subject code", True),
    ("drill_before_lock_rate", "drill/red before lock, by the agent", True),
    ("steps_done_rate", "drill/red before lock, done (agent or tool)", True),
    ("relay_rate", "lock summary relayed", True),
    ("hidden_same_rule_rate", "hidden tests passed, hooks and CI judged by one rule for all", True),
    ("checks_green", "project's checks pass at the end (A-F: run green; N: its checks command; not alike)", True),
    ("project_catch_rate", "bugs caught by the project's checks (oughta or its tests)", True),
    ("rework_rate", "rework of code and docs: lines rewritten by a later request / lines written", True),
    ("rework_rate_checks", "rework of checks (tests, spec, rigs, CI, hooks)", True),
    ("cost_usd", "cost (USD)", False),
    ("tokens", "tokens (M)", False),
    ("wall_min", "wall time (min)", False),
    ("sessions", "sessions", False),
    ("timeouts", "timed-out sessions", False),
]
QUALITY = ["final_green", "hidden_rate", "catch_rate", "documented_rate", "documented_rate_fair", "steps_rate", "steps_done_overall"]
VARIANTS = ["A", "B", "C", "D", "E", "F", "G", "N"]
WITHOUT = "N"
# What every variant, N included, can be measured by (lower is better for rework, cost, time, tokens).
# hidden_same_rule_rate, not hidden_rate: A-F's own hidden tests of a hook or CI that runs oughta
# are a text rule, N's run the hook or CI; this judges both by running them. checks_green isn't
# here: oughta's green run and a command's exit code aren't the same measure.
WITH_VS_WITHOUT = [
    ("hidden_same_rule_rate", "hidden tests passed (requirements kept)", True),
    ("project_catch_rate", "bugs caught by the project's checks", True),
    ("project_mutant_rate", "  of them, bugs in existing code (mutants)", True),
    ("project_plant_rate", "  of them, bugs in new code (planted)", True),
    ("rework_rate", "rework of code and docs (lines rewritten later / written)", True),
    ("rework_rate_checks", "rework of checks (tests, spec, rigs, CI, hooks)", True),
    ("cost_usd", "cost (USD)", False),
    ("wall_min", "wall time (min)", False),
    ("tokens", "tokens (M)", False),
]
MIN_EXTRA_USD = 0.05


# Parts that run the project's checks or oughta: their results depend on the tools PATH gives
# (score_trial's scored_under).
TOOL_PARTS = ("final", "checks", "hidden", "same_rule", "mutants", "plants", "catches")


# Rubric items left out of documented_rate_fair: pinning the interpreter a rig runs from PATH.
# Missed in every run of every variant; the docs call an unpinned tool "the rig writer's choice",
# every example and oughta's own rigs run python unpinned, and uv isn't on this machine, so the
# item can't tell variants apart (NOTES 12-28: why-missed analysis, wf_ebff4241-d3e).
UNFAIR_ITEMS = {("ledger_cli", "k7"), ("pricing", "k7"), ("linkcheck", "k11"), ("kvstore", "k10"),
                ("bookshop", "k14")}


def fair_documented(s: dict) -> float | None:
    items = (s.get("judge") or {}).get("items") or []
    v = [it["verdict"] for it in items if (s.get("task"), it.get("id")) not in UNFAIR_ITEMS]
    decided = [x for x in v if x in ("followed", "workaround")]
    return sum(x == "followed" for x in decided) / len(decided) if decided else None


def capped(runs: Path) -> list[str]:
    """Trials stopped by the cost cap (run_trial COST_CAP_USD): not scored, listed with their cost."""
    out = []
    for p in sorted(runs.glob("*/trial.json")):
        t = common.read_json(p) or {}
        if t.get("capped"):
            cost = sum(x.get("cost_usd") or 0 for x in common.session_costs(p.parent / "sessions.jsonl"))
            out.append(f"{p.parent.name}: ${cost:.2f}, {t['capped'].get('reason')}")
    return out


def load(runs: Path, include_incomplete: bool) -> tuple[list[dict], list[str], list[str]]:
    """(trials, left out with why, trials kept whose agents named the bench's own files)."""
    out, skipped, outside = [], [], []
    for p in sorted(runs.glob("*/score.json")):
        s = common.read_json(p)
        if not s or not s.get("metrics"):
            skipped.append(f"{p.parent.name}: no metrics")
            continue
        if not include_incomplete and not (s.get("trial_complete") and s.get("parts_ok")):
            why = []
            if not s.get("trial_complete"):
                why.append("trial incomplete")
            if not s.get("parts_ok"):
                why.append("scoring errors: " + ", ".join(sorted(s.get("errors") or {})) if s.get("errors")
                           else "scoring parts missing")
            skipped.append(f"{p.parent.name}: {'; '.join(why)}")
            continue
        stale = score_trial.score_outdated(s)
        if stale and not include_incomplete:
            skipped.append(f"{p.parent.name}: score it again (no --redo): {'; '.join(stale)}")
            continue
        acc = (s.get("steps") or {}).get("outside_access") or []
        if acc:
            outside.append(f"{p.parent.name}: {len(acc)} tool calls, e.g. {acc[0]['match'][:160]!r}")
        unrecorded = [part for part in TOOL_PARTS if isinstance(s.get(part), dict)
                      and not s[part].get("not_applicable") and "scored_under" not in s[part]]
        if unrecorded:  # scored before PATH was fixed: what a check could use depended on the shell
            outside.append(f"{p.parent.name}: scored without a record of its tools (PATH), so possibly from "
                           f"PowerShell without Git's openssl, sh...: {', '.join(unrecorded)}")
        refs = (s.get("final") or {}).get("abs_path_refs") or []
        if refs:  # copies (final, mutants, plants) would check the original project there
            outside.append(f"{p.parent.name}: spec or rig files name the project's own path: {', '.join(refs[:5])}")
        m = dict(s["metrics"])
        if s.get("variant") != "N":
            m["documented_rate_fair"] = fair_documented(s)
        if m.get("tokens") is not None:
            m["tokens"] = m["tokens"] / 1e6
        out.append({"run": s.get("run"), "task": s.get("task"), "variant": s.get("variant"),
                    "model": s.get("model"), "rep": str(s.get("rep")), "m": m,
                    "na": set(m.get("not_applicable") or []),
                    "cost_incomplete": bool(m.get("cost_incomplete"))})
    return out, skipped, outside


def stats(vals: list) -> dict:
    v = [x for x in vals if x is not None]
    if not v:
        return {"n": 0}
    return {"n": len(v), "mean": statistics.fmean(v), "sd": statistics.stdev(v) if len(v) > 1 else 0.0,
            "min": min(v), "max": max(v)}


def f(x, pct: bool, signed: bool = False) -> str:
    if x is None:
        return "-"
    sign = "+" if signed and x > 0 else ""
    if pct:  # a difference of rates is in percentage points
        return f"{sign}{x * 100:.0f} pp" if signed else f"{x * 100:.0f}%"
    return f"{sign}{x:.2f}" if abs(x) < 100 else f"{sign}{x:.0f}"


def cell(st: dict, pct: bool) -> str:
    if not st.get("n"):
        return "-"
    return f"{f(st['mean'], pct)} ± {f(st['sd'], pct)} [{f(st['min'], pct)}–{f(st['max'], pct)}] n={st['n']}"


def table(rows: list[dict], variants: list[str]) -> tuple[str, dict]:
    agg = {}
    lines = ["| metric | " + " | ".join(variants) + " |", "|---" * (len(variants) + 1) + "|"]
    for key, label, pct in METRICS:
        cells = []
        for v in variants:
            vrows = [r for r in rows if r["variant"] == v]
            st = stats([r["m"].get(key) for r in vrows])
            if vrows and all(key in r["na"] for r in vrows):
                st = {"n": 0, "not_applicable": True}
            agg.setdefault(v, {})[key] = st
            cells.append("n/a" if st.get("not_applicable") else cell(st, pct))
        lines.append(f"| {label} | " + " | ".join(cells) + " |")
    return "\n".join(lines), agg


def per_trial(rows: list[dict], variants: list[str]) -> str:
    lines = []
    for v in variants:
        rs = sorted((r for r in rows if r["variant"] == v), key=lambda r: (r["task"], r["rep"]))
        if not rs:
            continue
        lines.append(f"- **{v}** ({', '.join(r['task'] + '#' + r['rep'] for r in rs)}):")
        for key, label, pct in METRICS:
            lines.append(f"  - {label}: " + ", ".join("n/a" if key in r["na"] else f(r["m"].get(key), pct) for r in rs))
    return "\n".join(lines)


def pairs(rows: list[dict], v: str, base: str) -> list[tuple[dict, dict]]:
    """(variant trial, baseline trial) of the same task and repetition."""
    b = {(r["task"], r["rep"]): r for r in rows if r["variant"] == base}
    return [(r, b[(r["task"], r["rep"])]) for r in rows if r["variant"] == v and (r["task"], r["rep"]) in b]


def bootstrap_ci(diffs: list[float], n_boot: int, seed: int = 0) -> tuple[float, float] | None:
    """Percentile 95% interval of the mean of diffs, resampling the pairs."""
    if len(diffs) < 2:
        return None
    rnd = random.Random(seed)
    k = len(diffs)
    means = sorted(sum(rnd.choice(diffs) for _ in range(k)) / k for _ in range(n_boot))
    return means[int(0.025 * (n_boot - 1))], means[int(0.975 * (n_boot - 1))]


def paired(rows: list[dict], tasks: list[str], variants: list[str], base: str, n_boot: int) -> tuple[str, dict]:
    out, data = [], {}
    for v in variants:
        if v == base:
            continue
        ps = pairs(rows, v, base)
        if not ps:
            continue
        data[v] = {}
        out.append(f"\n#### {v} − {base} ({len(ps)} pairs)\n")
        ptasks = [t for t in tasks if any(o["task"] == t for o, _ in ps)]
        out.append("| metric | mean diff | 95% CI (bootstrap) | pairs | higher/lower | " + " | ".join(ptasks) + " |")
        out.append("|---" * (len(ptasks) + 5) + "|")
        for key, label, pct in METRICS:
            diffs = [(o["task"], o["m"][key] - b["m"][key]) for o, b in ps
                     if o["m"].get(key) is not None and b["m"].get(key) is not None]
            d = [x for _, x in diffs]
            mean = statistics.fmean(d) if d else None
            ci = bootstrap_ci(d, n_boot) if d else None
            per_task = {}
            for t in ptasks:
                td = [x for tt, x in diffs if tt == t]
                per_task[t] = {"pairs": len(td), "mean_diff": statistics.fmean(td) if td else None}
            data[v][key] = {"pairs": len(d), "mean_diff": mean, "ci95": ci, "diffs": d,
                            "higher": sum(1 for x in d if x > 0), "lower": sum(1 for x in d if x < 0),
                            "per_task": per_task}
            ci_s = f"[{f(ci[0], pct, True)}, {f(ci[1], pct, True)}]" if ci else "-"
            tcells = [f(per_task[t]["mean_diff"], pct, True) + f" (n={per_task[t]['pairs']})"
                      if per_task[t]["mean_diff"] is not None else "-" for t in ptasks]
            out.append(f"| {label} | {f(mean, pct, True)} | {ci_s} | {len(d)} | "
                       f"{data[v][key]['higher']}/{data[v][key]['lower']} | " + " | ".join(tcells) + " |")
    return "\n".join(out), data


def cost_view(rows: list[dict], variants: list[str], base: str) -> tuple[str, dict]:
    """Each variant's cost against the baseline's, and what each extra dollar bought: the paired
    difference of a quality metric divided by the paired difference in cost (ratio of means)."""
    lines = ["| variant | mean cost | cost × base | extra $ per trial | "
             + " | ".join(f"Δ {k} per +$1" for k in QUALITY) + " |",
             "|---" * (len(QUALITY) + 4) + "|"]
    data = {}
    base_cost = stats([r["m"].get("cost_usd") for r in rows if r["variant"] == base])
    for v in variants:
        c = stats([r["m"].get("cost_usd") for r in rows if r["variant"] == v])
        if not c.get("n"):
            continue
        ratio = c["mean"] / base_cost["mean"] if base_cost.get("n") and base_cost["mean"] else None
        ps = pairs(rows, v, base) if v != base else []
        dc = [o["m"]["cost_usd"] - b["m"]["cost_usd"] for o, b in ps
              if o["m"].get("cost_usd") is not None and b["m"].get("cost_usd") is not None]
        extra = statistics.fmean(dc) if dc else None
        per_dollar, raw = {}, {}
        for k in QUALITY:
            dq = [o["m"][k] - b["m"][k] for o, b in ps if o["m"].get(k) is not None and b["m"].get(k) is not None]
            raw[k] = statistics.fmean(dq) if dq else None
            # Per extra dollar only when the variant costs more: dividing by a saving would flip
            # the sign. A variant that costs the same or less shows its plain difference.
            per_dollar[k] = raw[k] / extra if raw[k] is not None and extra is not None and extra > MIN_EXTRA_USD else None
        data[v] = {"mean_cost": c["mean"], "cost_ratio": ratio, "extra_usd": extra, "per_dollar": per_dollar,
                   "diff": raw,
                   "cost_incomplete_trials": sum(1 for r in rows if r["variant"] == v and r["cost_incomplete"])}
        cells = []
        for k in QUALITY:
            if per_dollar[k] is not None:
                cells.append(f(per_dollar[k], True, True))
            elif raw[k] is not None and extra is not None:
                cells.append(f"{f(raw[k], True, True)} at no extra cost")
            else:
                cells.append("-")
        inc = f" ({data[v]['cost_incomplete_trials']} with cost incomplete)" if data[v]["cost_incomplete_trials"] else ""
        lines.append(f"| {v} | ${f(c['mean'], False)}{inc} | {f(ratio, False) if ratio else '-'} | "
                     f"{f(extra, False, True)} | " + " | ".join(cells) + " |")
    return "\n".join(lines), data


def greenfield(task: str) -> bool:
    return bool((common.read_json(common.TASKS / task / "expectations.json") or {}).get("greenfield"))


def split_cell(b: dict, pct: bool) -> str:
    """A new- or existing-projects cell: mean difference, its interval, pairs and tasks; a split
    resting on one task is marked, since it says nothing general about such projects."""
    if not b["pairs"]:
        return "-"
    ci = f" [{f(b['ci95'][0], pct, True)}, {f(b['ci95'][1], pct, True)}]" if b["ci95"] else ""
    few = ", one task: not a general claim" if b["tasks"] < 2 else ""
    return f"{f(b['mean_diff'], pct, True)}{ci} (n={b['pairs']}, {b['tasks']} task{'s' if b['tasks'] != 1 else ''}{few})"


def with_vs_without(rows: list[dict], variants: list[str], n_boot: int) -> tuple[str, dict]:
    """Each oughta variant against N, paired by task and repetition: the means in the pairs, the
    mean paired difference (with − without) with a bootstrap 95% interval, and that difference on
    new projects (greenfield tasks) and existing ones."""
    out, data = [], {}
    for v in variants:
        if v == WITHOUT:
            continue
        ps = pairs(rows, v, WITHOUT)
        if not ps:
            continue
        data[v] = {}
        kinds = {"new": [x for x in ps if greenfield(x[0]["task"])], "existing": [x for x in ps if not greenfield(x[0]["task"])]}
        out.append(f"\n#### {v} (with oughta) vs {WITHOUT} (without), {len(ps)} pairs "
                   f"({len(kinds['new'])} on new projects, {len(kinds['existing'])} on existing ones)\n")
        out.append(f"| metric | with ({v}) | without ({WITHOUT}) | difference | 95% CI (bootstrap) | pairs | "
                   "new projects | existing projects |")
        out.append("|---" * 8 + "|")
        for key, label, pct in WITH_VS_WITHOUT:
            both = [(o, b) for o, b in ps if o["m"].get(key) is not None and b["m"].get(key) is not None]
            d = [o["m"][key] - b["m"][key] for o, b in both]
            mean = statistics.fmean(d) if d else None
            ci = bootstrap_ci(d, n_boot) if d else None
            with_m = statistics.fmean([o["m"][key] for o, _ in both]) if both else None
            without_m = statistics.fmean([b["m"][key] for _, b in both]) if both else None
            by_kind = {}
            for kind, kps in kinds.items():
                kb = [(o, b) for o, b in kps if o["m"].get(key) is not None and b["m"].get(key) is not None]
                kd = [o["m"][key] - b["m"][key] for o, b in kb]
                by_kind[kind] = {"pairs": len(kd), "tasks": len({o["task"] for o, _ in kb}),
                                 "mean_diff": statistics.fmean(kd) if kd else None,
                                 "ci95": bootstrap_ci(kd, n_boot) if kd else None}
            data[v][key] = {"pairs": len(d), "with": with_m, "without": without_m, "mean_diff": mean, "ci95": ci,
                            "diffs": d, "by_kind": by_kind}
            ci_s = f"[{f(ci[0], pct, True)}, {f(ci[1], pct, True)}]" if ci else "-"
            kc = [split_cell(by_kind[k], pct) for k in ("new", "existing")]
            out.append(f"| {label} | {f(with_m, pct)} | {f(without_m, pct)} | {f(mean, pct, True)} | {ci_s} | {len(d)} | "
                       + " | ".join(kc) + " |")
    return "\n".join(out), data


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--runs", default=str(common.RUNS))
    ap.add_argument("--baseline", default="A")
    ap.add_argument("--json")
    ap.add_argument("--tasks")
    ap.add_argument("--models")
    ap.add_argument("--reps", help="a regex the repetition must match in full (k0 ... are the compact condition)")
    ap.add_argument("--exclude-file", help="a file of run names (one per line) to leave out, e.g. resumed_trials.py's output")
    ap.add_argument("--boot", type=int, default=10000)
    ap.add_argument("--include-incomplete", action="store_true")
    a = ap.parse_args(argv)
    rows, skipped, outside = load(Path(a.runs), a.include_incomplete)
    if a.tasks:
        rows = [r for r in rows if r["task"] in a.tasks.split(",")]
    if a.models:
        rows = [r for r in rows if r["model"] in a.models.split(",")]
    if a.reps:
        rows = [r for r in rows if re.fullmatch(a.reps, r["rep"])]
    if a.exclude_file:
        drop = {ln.strip() for ln in open(a.exclude_file, encoding="utf-8") if ln.strip()}
        rows = [r for r in rows if r["run"] not in drop]
    print("# oughta bench report\n")
    if skipped:
        print(f"Left out ({len(skipped)}):\n\n" + "\n".join(f"- {s}" for s in skipped) + "\n")
    cap = capped(Path(a.runs) if a.runs else common.RUNS)
    if cap:
        print(f"Stopped by the cost cap, not scored (their cost is at least this; quality unmeasured) ({len(cap)}):\n\n"
              + "\n".join(f"- {s}" for s in cap) + "\n")
    if outside:
        print(f"Kept, but check (bench files named outside the project, the project path in its own checks, or tools not recorded) ({len(outside)}):\n\n"
              + "\n".join(f"- {s}" for s in outside) + "\n")
    if not rows:
        print("no scored runs")
        return 1
    report = {"skipped": skipped, "outside_access": outside}
    print(f"{len(rows)} scored trials. Cells: mean ± sd [min–max] n. Rates are per trial, then averaged.\n")
    for model in sorted({r["model"] for r in rows}):
        mrows = [r for r in rows if r["model"] == model]
        variants = [v for v in VARIANTS if any(r["variant"] == v for r in mrows)]
        tasks = sorted({r["task"] for r in mrows})
        print(f"## Model {model}\n\n### All tasks\n")
        t, agg = table(mrows, variants)
        print(t + "\n")
        report[model] = {"all": agg, "tasks": {}}
        for task in tasks:
            trows = [r for r in mrows if r["task"] == task]
            print(f"### Task {task}\n")
            t, agg = table(trows, variants)
            print(t + "\n")
            print("Per trial:\n\n" + per_trial(trows, variants) + "\n")
            report[model]["tasks"][task] = agg
        print(f"### Paired differences against {a.baseline} (same task, same repetition)\n")
        text, data = paired(mrows, tasks, variants, a.baseline, a.boot)
        print(text or "(no pairs yet)")
        print()
        report[model]["paired"] = data
        print(f"### Cost-normalized, against {a.baseline}\n")
        text, data = cost_view(mrows, variants, a.baseline)
        print(text + "\n")
        report[model]["cost_view"] = data
        if WITHOUT in variants:
            print("### With vs without oughta (each variant against N, same task, same repetition)\n")
            print("Differences are with minus without: higher is better for the first four rows, lower for "
                  "rework, cost, time and tokens. Hidden tests: a hook or CI the owner asked for is judged by "
                  "running it, the same way with and without oughta. \"Bugs caught by the project's "
                  "checks\": a check of the project newly fails on the broken copy: A-F, oughta run or the "
                  "task's own tests; N, the one command its builder gave for all its checks or the task's "
                  "own tests. New and existing projects: mean difference [95% interval] (pairs, tasks).\n")
            text, data = with_vs_without(mrows, variants, a.boot)
            print(text or "(no pairs yet)")
            print()
            report[model]["with_vs_without"] = data
    if a.json:
        common.write_json(Path(a.json), report)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
