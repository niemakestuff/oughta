"""File-change events for the bench: a Claude Code hook (PreToolUse, PostToolUse,
PostToolUseFailure) that every session gets through `--settings`, and the same recording for
the harness's own steps (variant D's driver).

Usage (as a hook; the hook's JSON arrives on stdin):
  edit_hook.py --run-dir DIR --proj DIR --role ROLE [--request RID] [--step STEP] --phase pre|post

Appends to RUN_DIR/edits.jsonl:
  {"event": "pre", "ts", "session", "tool", "tool_use_id"}       when a tool call starts
  {"event": "post", "ts", "session", "role", "request", "step", "tool", "tool_use_id",
   "changed": {path: sha1 | null}, "before": {path: sha1 | null}}  after a call that changed files
  {"event": "baseline", "ts", "session", "role", "request", "step", "files": {path: sha1}}
                                                                    when a session starts (spec and
                                                                    .oughta files only)
Paths are relative to the project, `/`-separated; null means deleted. The snapshot is
common.snapshot (no .git, rig state, caches). The content of every spec and .oughta file seen is
kept in RUN_DIR/blobs/<sha1>, so the scorer can rebuild rigs and the lock as they were at any
time. The hook never fails the tool call: any error is written to RUN_DIR/edit-hook-errors.log
and it exits 0.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import os
import sys
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import common  # noqa: E402

BLOB_MAX = 2 * 1024 * 1024


def kept(rel: str) -> bool:
    """Files whose content is kept: the spec and everything in .oughta (state excluded by the
    snapshot)."""
    return rel.startswith("oughts/") or rel.startswith(".oughta/")


def _snap_path(run_dir: Path, key: str) -> Path:
    safe = "".join(c if c.isalnum() or c in "-_." else "_" for c in key)
    return run_dir / "snap" / f"{safe}.json"


class _Lock:
    """A lock file per session key: hooks of calls that run at once don't race on the baseline."""

    def __init__(self, path: Path) -> None:
        self.path = path.with_suffix(".lock")

    def __enter__(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        t0 = time.time()
        while True:
            try:
                fd = os.open(self.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
                os.write(fd, str(os.getpid()).encode())
                os.close(fd)
                return self
            except FileExistsError:
                try:
                    if time.time() - self.path.stat().st_mtime > 60:
                        self.path.unlink()
                        continue
                except OSError:
                    pass
                if time.time() - t0 > 50:
                    return self  # give up waiting; better a racy record than a stuck hook
                time.sleep(0.05)

    def __exit__(self, *exc):
        try:
            self.path.unlink()
        except OSError:
            pass


def _store_blobs(run_dir: Path, proj: Path, files: dict[str, str | None]) -> None:
    blobs = run_dir / "blobs"
    for rel, sha in files.items():
        if not sha or sha == "unreadable" or not kept(rel):
            continue
        dst = blobs / sha
        if dst.exists():
            continue
        try:
            data = (proj / rel).read_bytes()
        except OSError:
            continue
        if len(data) > BLOB_MAX:
            continue
        blobs.mkdir(parents=True, exist_ok=True)
        tmp = dst.with_suffix(f".{os.getpid()}.tmp")
        tmp.write_bytes(data)
        try:
            os.replace(tmp, dst)
        except OSError:
            tmp.unlink(missing_ok=True)


def baseline(run_dir: Path | str, proj: Path | str, key: str, meta: dict) -> None:
    """Take the session's starting snapshot (before it runs), so its first call's changes are its
    own; record the spec and .oughta files as they are then."""
    run_dir, proj = Path(run_dir), Path(proj)
    sp = _snap_path(run_dir, key)
    with _Lock(sp):
        snap = common.snapshot(proj)
        _store_blobs(run_dir, proj, snap)
        common.write_json(sp, snap)
        common.append_jsonl(run_dir / "edits.jsonl", {
            "event": "baseline", "ts": common.now_iso(), "session": key, **meta,
            "files": {k: v for k, v in sorted(snap.items()) if kept(k)}})


def record(run_dir: Path | str, proj: Path | str, key: str, meta: dict, tool: str | None,
           tool_use_id: str | None = None, start: str | None = None) -> list[str]:
    """Diff the project against the session's last snapshot; append a post event if anything
    changed. Returns the changed paths. start: when the change began, for callers with no pre
    event (the driver's own steps)."""
    run_dir, proj = Path(run_dir), Path(proj)
    sp = _snap_path(run_dir, key)
    with _Lock(sp):
        before = common.read_json(sp)
        snap = common.snapshot(proj)
        common.write_json(sp, snap)
        if before is None:
            # No baseline (the session wasn't started by the harness): nothing to compare with.
            common.append_jsonl(run_dir / "edit-hook-errors.log",
                                {"ts": common.now_iso(), "session": key, "error": "no baseline"})
            return []
        changed = common.snapshot_diff(before, snap)
        if changed:
            files = {p: snap.get(p) for p in changed}
            _store_blobs(run_dir, proj, files)
            common.append_jsonl(run_dir / "edits.jsonl", {
                "event": "post", "ts": common.now_iso(), "session": key, **meta, "tool": tool,
                "tool_use_id": tool_use_id, **({"start": start} if start else {}), "changed": files,
                "before": {p: before.get(p) for p in changed}})
        return changed


# Commands that stop processes by name (or every process of a program) rather than by PID: on a
# shared machine they stop other people's programs too, and on the bench machine they killed the
# harness itself (kvstore-F-f3 ran `taskkill //F //IM python.exe`, 12-28). Denied before they run,
# the same for every variant and role.
KILL_BY_NAME = re.compile(
    r"taskkill\b[^\n;&|]*\s[-/]{1,2}im\b"
    r"|stop-process\b[^\n;&|]*-(process)?name\b"
    r"|\b(pkill|killall)\b"
    r"|wmic\b[^\n]*\bprocess\b[^\n]*\b(delete|terminate)\b"
    r"|get-process\b[^|\n]*\|\s*stop-process\b",
    re.I)
KILL_DENIED = ("Stopping processes by name stops every process of that program on this machine, "
               "including programs that aren't yours. Stop only what you started, by its PID: save "
               "the PID when you start it (`$!` in bash, `$p = Start-Process ... -PassThru` in "
               "PowerShell) and kill that PID.")


def kill_by_name(hook: dict) -> bool:
    if hook.get("tool_name") not in ("Bash", "PowerShell"):
        return False
    return bool(KILL_BY_NAME.search(str((hook.get("tool_input") or {}).get("command") or "")))


# Kills by a literal PID. Git Bash's `ps` lists every process its shells started on the machine,
# the harness's own included, and homelab-G-f1 killed the bench that way (`kill 747015 748121`,
# 12-29). A literal PID is allowed only for a process of this session (a descendant of the
# session's claude process); `$!`, `$pid` and other variables are the agent's own and pass.
KILL_PIDS = [
    (re.compile(r"(?<![\w-])kill\b((?:\s+-{1,2}[\w=-]+)*)((?:\s+\d+)+)"), "msys"),
    (re.compile(r"taskkill\b[^\n;&|]*?[-/]{1,2}pid\s+(\d+)", re.I), "win"),
    (re.compile(r"stop-process\b[^\n;&|]*?-id\s+([\d,\s]+)", re.I), "win"),
]
PID_DENIED = ("PID {pid} isn't a process you started in this session: `ps` and Task Manager list "
              "other programs on this machine too. Stop only what you started, by the PID you saved "
              "when you started it (`$!` in bash, `$p = Start-Process ... -PassThru` in PowerShell).")


def _processes() -> dict[int, tuple[int, str]]:
    """{pid: (parent pid, exe name)} of every process (Windows Toolhelp snapshot)."""
    import ctypes
    from ctypes import wintypes

    class PE(ctypes.Structure):
        _fields_ = [("dwSize", wintypes.DWORD), ("cntUsage", wintypes.DWORD),
                    ("th32ProcessID", wintypes.DWORD), ("th32DefaultHeapID", ctypes.c_void_p),
                    ("th32ModuleID", wintypes.DWORD), ("cntThreads", wintypes.DWORD),
                    ("th32ParentProcessID", wintypes.DWORD), ("pcPriClassBase", ctypes.c_long),
                    ("dwFlags", wintypes.DWORD), ("szExeFile", ctypes.c_wchar * 260)]

    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    snap = k32.CreateToolhelp32Snapshot(0x2, 0)
    out = {}
    e = PE()
    e.dwSize = ctypes.sizeof(PE)
    ok = k32.Process32FirstW(snap, ctypes.byref(e))
    while ok:
        out[e.th32ProcessID] = (e.th32ParentProcessID, e.szExeFile.lower())
        ok = k32.Process32NextW(snap, ctypes.byref(e))
    k32.CloseHandle(snap)
    return out


def _winpid(msys_pid: int) -> int:
    """The Windows PID of a Git Bash PID (its /proc/N/winpid), or the number itself."""
    r = subprocess.run([common.find_bash(), "-c", f"cat /proc/{msys_pid}/winpid 2>/dev/null"],
                       capture_output=True, text=True, timeout=30)
    out = (r.stdout or "").strip()
    return int(out) if out.isdigit() else msys_pid


def foreign_pid(hook: dict) -> int | None:
    """A literal PID the command would kill that isn't a descendant of this session's claude
    process, or None."""
    if os.name != "nt" or hook.get("tool_name") not in ("Bash", "PowerShell"):
        return None
    cmd = str((hook.get("tool_input") or {}).get("command") or "")
    targets = []
    for pat, kind in KILL_PIDS:
        for m in pat.finditer(cmd):
            nums = re.findall(r"\d+", m.group(m.lastindex))
            targets += [(int(n), kind) for n in nums]
    if not targets:
        return None
    procs = _processes()
    root, p = None, os.getpid()
    for _ in range(40):  # the nearest claude ancestor is the session
        if p not in procs:
            break
        if procs[p][1].startswith("claude"):
            root = p
            break
        p = procs[p][0]
    if root is None:
        return None  # can't tell: not this guard's call
    kids: dict[int, list[int]] = {}
    for pid, (ppid, _) in procs.items():
        kids.setdefault(ppid, []).append(pid)
    mine, todo = set(), [root]
    while todo:
        x = todo.pop()
        for c in kids.get(x, []):
            if c not in mine:
                mine.add(c)
                todo.append(c)
    for n, kind in targets:
        w = _winpid(n) if kind == "msys" else n
        if w in procs and w not in mine:
            return n
    return None


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--run-dir", required=True)
    ap.add_argument("--proj", required=True)
    ap.add_argument("--role", required=True)
    ap.add_argument("--request")
    ap.add_argument("--step")
    ap.add_argument("--phase", choices=["pre", "post"], required=True)
    a = ap.parse_args(argv)
    run_dir = Path(a.run_dir)
    try:
        raw = sys.stdin.buffer.read().decode("utf-8", errors="replace")
        hook = json.loads(raw) if raw.strip() else {}
        key = hook.get("session_id") or "unknown"
        tool = hook.get("tool_name")
        tuid = hook.get("tool_use_id")
        foreign = foreign_pid(hook) if a.phase == "pre" else None
        if foreign is not None:
            common.append_jsonl(run_dir / "edits.jsonl", {
                "event": "denied_foreign_kill", "ts": common.now_iso(), "session": key, "tool": tool,
                "tool_use_id": tuid, "pid": foreign,
                "command": str((hook.get("tool_input") or {}).get("command"))[:500]})
            print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse",
                                                     "permissionDecision": "deny",
                                                     "permissionDecisionReason": PID_DENIED.format(pid=foreign)}}))
            return 0
        if a.phase == "pre" and kill_by_name(hook):
            common.append_jsonl(run_dir / "edits.jsonl", {
                "event": "denied_kill_by_name", "ts": common.now_iso(), "session": key, "tool": tool,
                "tool_use_id": tuid, "command": str((hook.get("tool_input") or {}).get("command"))[:500]})
            print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse",
                                                     "permissionDecision": "deny",
                                                     "permissionDecisionReason": KILL_DENIED}}))
            return 0
        if a.phase == "pre":
            common.append_jsonl(run_dir / "edits.jsonl", {
                "event": "pre", "ts": common.now_iso(), "session": key, "tool": tool,
                "tool_use_id": tuid})
        else:
            meta = {"role": a.role, "request": a.request, "step": a.step}
            record(run_dir, Path(a.proj), key, meta, tool, tuid)
    except Exception:  # noqa: BLE001 - a hook must never break the agent's tool call
        try:
            with open(run_dir / "edit-hook-errors.log", "a", encoding="utf-8") as f:
                f.write(f"{common.now_iso()} {traceback.format_exc()}\n")
        except OSError:
            pass
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
