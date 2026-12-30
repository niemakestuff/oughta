"""For the most-missed documented ways: did the builder read the doc topic that states it?
Counts runs (rep != 0, oughta variants) whose oughta-log.jsonl has `oughta help TOPIC`."""
import json, glob, os, sys
from collections import Counter
sys.stdout.reconfigure(encoding="utf-8")
topics = Counter(); runs = 0
per_run = {}
for d in glob.glob("runs/*"):
    run = os.path.basename(d)
    try:
        t, v, m, rep = run.rsplit("-", 3)
    except ValueError:
        continue
    if rep == "0" or v == "N" or not os.path.exists(f"{d}/oughta-log.jsonl"):
        continue
    runs += 1
    seen = set()
    for line in open(f"{d}/oughta-log.jsonl", encoding="utf-8"):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        a = r.get("argv") or []
        if len(a) > 2 and a[1] == "help":
            seen.add(a[2])
    per_run[run] = seen
    topics.update(seen)
print(f"{runs} runs")
for t, n in topics.most_common(60):
    print(f"{n:4d} {t}")
