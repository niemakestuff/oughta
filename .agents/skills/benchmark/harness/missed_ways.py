"""Ranks the tasks' documented ways (rubric items) by how often oughta agents missed them
(judge verdict 'workaround'), over every scored run except pilot 1 (rep 0) and N."""
import json, glob, os, sys
from collections import defaultdict
sys.stdout.reconfigure(encoding="utf-8")
stat = defaultdict(lambda: {"f": 0, "w": 0, "runs": []})
for p in glob.glob("runs/*/score.json"):
    run = os.path.basename(os.path.dirname(p))
    t, v, m, rep = run.rsplit("-", 3)
    if rep == "0" or v == "N":
        continue
    j = json.load(open(p, encoding="utf-8")).get("judge") or {}
    for it in j.get("items") or []:
        k = (t, it["id"])
        if it["verdict"] == "followed":
            stat[k]["f"] += 1
        elif it["verdict"] == "workaround":
            stat[k]["w"] += 1
            stat[k]["runs"].append(v)
rub = {}
for t in {k[0] for k in stat}:
    r = json.load(open(f"tasks/{t}/rubric.json", encoding="utf-8"))
    for it in (r["items"] if isinstance(r, dict) else r):
        rub[(t, it["id"])] = (it.get("situation", ""), it.get("doc", ""))
rows = sorted(stat.items(), key=lambda kv: -kv[1]["w"] / ((kv[1]["f"] + kv[1]["w"]) or 1))
top = int(sys.argv[1]) if len(sys.argv) > 1 else 25
for k, v in rows[:top]:
    n = v["f"] + v["w"]
    s, d = rub.get(k, ("", ""))
    print(f"{k[0]}/{k[1]}: missed {v['w']}/{n} ({''.join(sorted(v['runs']))}) | {s[:120]} | doc: {d}")
