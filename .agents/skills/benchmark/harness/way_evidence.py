"""Prints every scored run's judge verdict and evidence for one rubric item, plus whether
the builder read each given help topic. Usage: python harness/way_evidence.py TASK ITEM [TOPIC...]"""
import json, glob, os, sys
sys.stdout.reconfigure(encoding="utf-8")
task, item, topics = sys.argv[1], sys.argv[2], sys.argv[3:]
r = json.load(open(f"tasks/{task}/rubric.json", encoding="utf-8"))
for it in (r["items"] if isinstance(r, dict) else r):
    if it["id"] == item:
        print(json.dumps(it, ensure_ascii=False, indent=1))
for p in sorted(glob.glob(f"runs/{task}-*/score.json")):
    run = os.path.basename(os.path.dirname(p))
    t, v, m, rep = run.rsplit("-", 3)
    if rep == "0" or v == "N":
        continue
    j = json.load(open(p, encoding="utf-8")).get("judge") or {}
    for it in j.get("items") or []:
        if it["id"] == item:
            read = set()
            log = os.path.join(os.path.dirname(p), "oughta-log.jsonl")
            if os.path.exists(log):
                for line in open(log, encoding="utf-8"):
                    try:
                        a = json.loads(line).get("argv") or []
                    except ValueError:
                        continue
                    if len(a) > 2 and a[1] == "help":
                        read.add(a[2])
            print(f"\n## {run}: {it['verdict']} (read: {', '.join(x for x in topics if x in read) or 'none of ' + ', '.join(topics)})")
            print(it.get("evidence", ""))
