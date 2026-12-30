"""Trials that were cut off mid-way (a HOLD, a 2 h batch kill, a crash) and resumed: their
run_trial.log has more than one start ("=== ...") before the trial finished. Prints one name per
line, for report.py --exclude-file (a sensitivity check: results without resumed trials)."""
import glob
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
for log in sorted(glob.glob("runs/*/run_trial.log")):
    run = os.path.basename(os.path.dirname(log))
    starts, finished_before = 0, False
    for line in open(log, encoding="utf-8", errors="replace"):
        if line.startswith("=== "):
            if finished_before:
                break  # later starts after a finish are no-op reruns
            starts += 1
        elif "finished with exit 0" in line:
            finished_before = True
    if starts > 1:
        print(run)
