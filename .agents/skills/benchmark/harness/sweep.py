"""Stops bench processes left running after what started them was killed: a process whose
command line names a scoring copy (obench/scratch/...) or a trial's project (obench/runs/NAME/...)
and whose parent process is gone. A scoring's own servers have a live parent while it runs, and a
trial's project servers are left alone while that trial runs (its .running lock is held), so only
orphans are stopped. run_batch calls sweep() when it starts and after each trial or scoring.
Also runnable alone: python harness/sweep.py (prints what it stopped)."""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402

_PS = r"""
Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'obench\\(scratch|runs)\\' } |
  ForEach-Object { [pscustomobject]@{ pid = [int]$_.ProcessId; ppid = [int]$_.ParentProcessId; cmd = $_.CommandLine } } |
  ConvertTo-Json -Compress
"""
_RUN = re.compile(r"obench[\\/]runs[\\/]([^\\/]+)[\\/]", re.I)


def orphans() -> list[dict]:
    if os.name != "nt":
        return []
    r = subprocess.run(["powershell", "-NoProfile", "-Command", _PS], capture_output=True, text=True, timeout=120)
    out = (r.stdout or "").strip()
    if not out:
        return []
    procs = json.loads(out)
    procs = procs if isinstance(procs, list) else [procs]
    found = []
    for p in procs:
        if common.pid_alive(p["ppid"]):
            continue
        m = _RUN.search(p["cmd"] or "")
        if m:
            lock = common.RUNS / m.group(1) / ".running"
            try:
                holder = int(lock.read_text().strip() or 0)
            except (OSError, ValueError):
                holder = 0
            if holder and common.pid_alive(holder):
                continue  # the trial is still running: its servers may be meant to outlive a step
        found.append(p)
    return found


def sweep() -> list[dict]:
    """Stops the orphans (whole tree) and returns them."""
    stopped = []
    for p in orphans():
        subprocess.run(["taskkill", "/PID", str(p["pid"]), "/T", "/F"], capture_output=True, text=True)
        stopped.append(p)
    return stopped


if __name__ == "__main__":
    for p in sweep():
        print(p["pid"], (p["cmd"] or "")[:160])
