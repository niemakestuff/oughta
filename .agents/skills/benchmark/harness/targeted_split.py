"""Documented-way rate per variant on the rubric items variant F's changes targeted vs the rest
(pinning items left out of both), fresh condition f0-f3: does F only fix what it was built for?"""
import glob
import json
import os
import sys
from collections import defaultdict

sys.stdout.reconfigure(encoding="utf-8")
PINNING = {("ledger_cli", "k7"), ("pricing", "k7"), ("linkcheck", "k11"), ("kvstore", "k10"), ("bookshop", "k14")}
# The four families of the why-missed analysis that F's docs and lock note address.
TARGETED = {("oncall", "k5"), ("homelab", "k7"),                      # sign-off
            ("bookshop", "k4"), ("pricing", "k2"),                    # README / docs examples
            ("ledger_cli", "k5"), ("ledger_cli", "k4"), ("linkcheck", "k10"), ("pricing", "k3"),
            ("notes_service", "k8"), ("kvstore", "k5"), ("kvstore", "k9")}  # decisions / structure
agg = defaultdict(lambda: {"t": [0, 0], "o": [0, 0]})
for p in glob.glob("runs/*/score.json"):
    run = os.path.basename(os.path.dirname(p))
    task, v, m, rep = run.rsplit("-", 3)
    if v == "N" or rep not in ("f0", "f1", "f2", "f3"):
        continue
    j = json.load(open(p, encoding="utf-8")).get("judge") or {}
    for it in j.get("items") or []:
        k = (task, it.get("id"))
        if k in PINNING or it["verdict"] not in ("followed", "workaround"):
            continue
        g = "t" if k in TARGETED else "o"
        agg[v][g][0] += it["verdict"] == "followed"
        agg[v][g][1] += 1
for v in sorted(agg):
    t, o = agg[v]["t"], agg[v]["o"]
    print(f"{v}: targeted {t[0]}/{t[1]} = {t[0] / t[1]:.0%} | other {o[0]}/{o[1]} = {o[0] / o[1]:.0%}")
