"""Print trials (task:variant:model:rep) that finished but aren't fully scored, from trial lists.

Usage: python harness/pending_scores.py LIST... > score-all.trials
Ordered by priority (see RANK), slow-to-score tasks (bookshop, kvstore) last within each; rep 0 (pilot 1, old format) is left out.
"""
import sys
import common
import score_trial

SLOW = ("bookshop", "kvstore")
seen, out = set(), []
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if not line or line.startswith("#") or line in seen:
            continue
        seen.add(line)
        t = line.split(":")
        if t[3] == "0":
            continue
        d = common.RUNS / "-".join(t)
        tr = common.read_json(d / "trial.json") or {}
        if not tr.get("ended_at"):
            continue
        sc = common.read_json(d / "score.json") or {}
        if sc.get("trial_complete") and sc.get("parts_ok") and not score_trial.score_outdated(sc):
            continue
        out.append(line)
# Most informative first: F (newest variant), then A, C, N, then E, then B and D; the normal
# condition (rep 90) after the fresh one; slow tasks last within each.
RANK = {"F": 0, "A": 1, "C": 1, "N": 1, "E": 2}
out.sort(key=lambda l: (RANK.get(l.split(":")[1], 3), l.split(":")[3] == "90", l.split(":")[0] in SLOW))
print("\n".join(out))
