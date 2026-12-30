"""Shared plumbing for the oughta bench: isolated Claude sessions, process control, snapshots.

Python 3 standard library only.
"""
from __future__ import annotations

import ctypes
import datetime as _dt
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from pathlib import Path

# The skill's folder (harness and tasks, in git), and the data folder (binaries, runs, scratch,
# locks; many gigabytes, never in git): OBENCH_DIR, else obench in the temp directory.
SKILL = Path(__file__).resolve().parent.parent
HARNESS = Path(__file__).resolve().parent
TASKS = SKILL / "tasks"
OBENCH = Path(os.environ.get("OBENCH_DIR") or Path(tempfile.gettempdir()) / "obench").resolve()
RUNS = OBENCH / "runs"
BINS = OBENCH / "bin"
SCRATCH = OBENCH / "scratch"

# Where an editor bundles Claude Code when `claude` isn't on PATH, under LOCALAPPDATA.
CLAUDE_FALLBACK = (
    "Zed/external_agents/registry/npx/claude-acp/node_modules/"
    "@anthropic-ai/claude-agent-sdk-win32-x64/claude.exe"
)
# Same tool lists as .agents/skills/feedback-farm/spawn.sh.
ALLOWED_TOOLS = "Bash,PowerShell,Read,Glob,Grep,WebFetch,WebSearch"
DISALLOWED_TOOLS = (
    "Agent,Workflow,Skill,RemoteTrigger,PushNotification,SendMessage,ListAgents,ScheduleWakeup,"
    "CronCreate,CronDelete,CronList"
)
DEFAULT_TIMEOUT_S = 90 * 60
# Tools that can change files: the edit hook runs around these.
EDIT_TOOLS = "Bash|PowerShell|Edit|Write|MultiEdit|NotebookEdit"
OWNER_MODEL = "haiku"
MAX_OWNER_ANSWERS = 2
# Actors in the bench log (OUGHTA_BENCH_ACTOR): null is an agent working on the task.
ACTOR_TOOL = "tool"      # variant D's driver itself
ACTOR_REVIEW = "review"  # independent reviewers: B's auditor, E's reviewer, D's review step
ACTOR_SCORER = "scorer"  # score_trial.py's own runs
# The Bash tool's own command timeout (default 2 min) would kill an `oughta lock` waiting on a
# review (variant E). Raised for every variant alike so tool behavior is the same everywhere.
BASH_TOOL_TIMEOUT_MS = "1200000"
OWNER_ANSWER = "Yes, go ahead with what you proposed."
# Variant N's first prompt says this where A-F's says "Use oughta (...) for it" (run_trial.py).
KEEP_CHECKED = "Keep what it does covered by checks."

# Environment variables of a parent Claude Code session that must not leak into isolated ones.
_KEEP_CLAUDE_VARS = {
    "CLAUDE_CONFIG_DIR", "CLAUDE_CODE_OAUTH_TOKEN", "CLAUDE_CODE_GIT_BASH_PATH",
    "CLAUDE_CODE_USE_BEDROCK", "CLAUDE_CODE_USE_VERTEX",
}
_STRIP_EXACT = {"CLAUDECODE", "CLAUDE_PID", "AI_AGENT", "CLAUDE_EFFORT", "CLAUDE_AGENT_SDK_VERSION"}

_TRANSIENT = re.compile(
    r"overloaded|api error|rate.?limit|connection error|econn|socket hang up|fetch failed|"
    r"request timed out|internal server error|service unavailable|bad gateway|usage limit|"
    r"\b(429|500|502|503|504|529)\b",
    re.I,
)
_USAGE_LIMIT = re.compile(r"usage limit|limit reached|resets? (at|in)", re.I)
RETRY_PAUSES_S = [60, 180, 300, 600, 900]
USAGE_LIMIT_PAUSE_S = 1800

SNAPSHOT_SKIP_DIRS = {
    ".git", "node_modules", ".venv", "venv", "__pycache__", ".pytest_cache", ".mypy_cache",
    ".ruff_cache", "target", ".tox",
}


# ---------------------------------------------------------------- small helpers

def now_iso() -> str:
    return _dt.datetime.now(_dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def parse_iso(ts: str | None) -> float | None:
    if not ts:
        return None
    try:
        return _dt.datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp()
    except ValueError:
        return None


def posix(p: Path | str) -> str:
    return Path(p).resolve().as_posix()


def read_json(path: Path, default=None, strict: bool = False):
    """The file's JSON, or default when it's missing (or, unless strict, not valid JSON: strict
    raises then, for a file whose loss would throw away paid work, such as score.json)."""
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        return default
    except json.JSONDecodeError:
        if strict:
            raise
        return default


def write_json(path: Path, data) -> None:
    """Atomic: written to a temp file of this process and thread, then renamed over path, so two
    writers never rename each other's half-written file."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f"{path.name}.{os.getpid()}-{threading.get_ident()}.tmp")
    tmp.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="")
    try:
        os.replace(tmp, path)
    except BaseException:
        tmp.unlink(missing_ok=True)
        raise


_APPEND_LOCK = threading.Lock()


def append_jsonl(path: Path, record: dict) -> None:
    """One line, whole: threads of one process (parallel review batches) take turns."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    line = json.dumps(record, ensure_ascii=False) + "\n"
    with _APPEND_LOCK, open(path, "a", encoding="utf-8") as f:
        f.write(line)


def read_jsonl(path: Path) -> list[dict]:
    out = []
    try:
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if line:
                    try:
                        out.append(json.loads(line))
                    except json.JSONDecodeError:
                        pass
    except FileNotFoundError:
        pass
    return out


def log(msg: str) -> None:
    print(f"[{_dt.datetime.now().strftime('%H:%M:%S')}] {msg}", file=sys.stderr, flush=True)


def find_claude() -> str:
    found = shutil.which("claude")
    if found:
        return found
    local = os.environ.get("LOCALAPPDATA")
    if local:
        cand = Path(local) / CLAUDE_FALLBACK
        if cand.exists():
            return str(cand)
    return "claude"


def rmtree(path: Path) -> None:
    """Delete a tree, read-only files (git objects) included."""
    path = Path(path)
    if not path.exists():
        return

    def onexc(func, p, exc):
        try:
            os.chmod(p, stat.S_IWRITE)
            func(p)
        except OSError:
            pass

    for _ in range(3):
        try:
            if sys.version_info >= (3, 12):
                shutil.rmtree(path, onexc=onexc)
            else:
                shutil.rmtree(path, onerror=lambda f, p, e: onexc(f, p, e))
        except OSError:
            pass
        if not path.exists():
            return
        time.sleep(2)


def copy_tree(src: Path, dst: Path, exclude_top: set[str] | None = None) -> None:
    exclude_top = exclude_top or set()

    def ignore(d, names):
        if Path(d).resolve() == Path(src).resolve():
            return [n for n in names if n in exclude_top]
        return []

    shutil.copytree(src, dst, symlinks=True, ignore=ignore)


def scratch_dir(label: str) -> Path:
    SCRATCH.mkdir(parents=True, exist_ok=True)
    d = SCRATCH / f"{label}-{uuid.uuid4().hex[:8]}"
    d.mkdir(parents=True)
    return d


# ---------------------------------------------------------------- snapshots

def snapshot(root: Path, sub: str | None = None, skip_top: set[str] | None = None,
             skip_state: bool = True) -> dict[str, str]:
    """relative posix path -> sha1 of content, for files under root (or root/sub)."""
    root = Path(root)
    base = root / sub if sub else root
    out: dict[str, str] = {}
    if not base.exists():
        return out
    skip_top = skip_top or set()
    for dirpath, dirnames, filenames in os.walk(base):
        rel_dir = Path(dirpath).relative_to(root).as_posix()
        keep = []
        for d in dirnames:
            rel = f"{rel_dir}/{d}" if rel_dir != "." else d
            if d in SNAPSHOT_SKIP_DIRS:
                continue
            if rel_dir == "." and d in skip_top:
                continue
            if skip_state and re.fullmatch(r"\.oughta/rigs/[^/]+/state", rel):
                continue
            keep.append(d)
        dirnames[:] = keep
        for f in filenames:
            rel = f"{rel_dir}/{f}" if rel_dir != "." else f
            if rel_dir == "." and f in skip_top:
                continue
            if f.endswith((".pyc", ".pyo")) or rel == ".oughta/run.guard":
                continue
            try:
                out[rel] = hashlib.sha1((Path(dirpath) / f).read_bytes()).hexdigest()
            except OSError:
                out[rel] = "unreadable"
    return out


def snapshot_diff(before: dict[str, str], after: dict[str, str]) -> list[str]:
    return sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))


# ---------------------------------------------------------------- process control

class _Job:
    """A Windows job object that kills every process in it when closed (whole process tree)."""

    def __init__(self) -> None:
        self.handle = None
        if os.name != "nt":
            return
        try:
            from ctypes import wintypes

            k32 = ctypes.WinDLL("kernel32", use_last_error=True)
            k32.CreateJobObjectW.restype = wintypes.HANDLE
            k32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
            k32.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
            k32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
            k32.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
            k32.CloseHandle.argtypes = [wintypes.HANDLE]

            class IO(ctypes.Structure):
                _fields_ = [(n, ctypes.c_ulonglong) for n in (
                    "a", "b", "c", "d", "e", "f")]

            class BASIC(ctypes.Structure):
                _fields_ = [
                    ("PerProcessUserTimeLimit", ctypes.c_int64), ("PerJobUserTimeLimit", ctypes.c_int64),
                    ("LimitFlags", wintypes.DWORD), ("MinimumWorkingSetSize", ctypes.c_size_t),
                    ("MaximumWorkingSetSize", ctypes.c_size_t), ("ActiveProcessLimit", wintypes.DWORD),
                    ("Affinity", ctypes.c_size_t), ("PriorityClass", wintypes.DWORD),
                    ("SchedulingClass", wintypes.DWORD)]

            class EXT(ctypes.Structure):
                _fields_ = [
                    ("Basic", BASIC), ("Io", IO), ("ProcessMemoryLimit", ctypes.c_size_t),
                    ("JobMemoryLimit", ctypes.c_size_t), ("PeakProcessMemoryUsed", ctypes.c_size_t),
                    ("PeakJobMemoryUsed", ctypes.c_size_t)]

            h = k32.CreateJobObjectW(None, None)
            if not h:
                return
            info = EXT()
            info.Basic.LimitFlags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            if not k32.SetInformationJobObject(h, 9, ctypes.byref(info), ctypes.sizeof(info)):
                k32.CloseHandle(h)
                return
            self.k32 = k32
            self.handle = h
        except Exception:  # noqa: BLE001 - fall back to taskkill
            self.handle = None

    def add(self, proc: subprocess.Popen) -> bool:
        if not self.handle:
            return False
        return bool(self.k32.AssignProcessToJobObject(self.handle, int(proc._handle)))  # noqa: SLF001

    def kill(self) -> None:
        if self.handle:
            self.k32.TerminateJobObject(self.handle, 1)

    def close(self) -> None:
        if self.handle:
            self.k32.CloseHandle(self.handle)
            self.handle = None


def _kill_tree(proc: subprocess.Popen, job: _Job) -> None:
    job.kill()
    if os.name == "nt":
        subprocess.run(["taskkill", "/PID", str(proc.pid), "/T", "/F"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    else:
        try:
            os.killpg(proc.pid, 9)
        except OSError:
            pass


def run_proc(cmd: list[str], cwd: Path | str | None = None, env: dict | None = None,
             timeout: float | None = None, stdin_text: str | None = None,
             kill_leftovers: bool = True) -> dict:
    """Run a command with its whole process tree contained; output goes through temp files, so
    a grandchild holding a pipe can't hang us. Returns {code, out, err, timed_out, wall_ms}."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    tag = uuid.uuid4().hex[:10]
    out_p, err_p, in_p = (SCRATCH / f".proc-{tag}.{s}" for s in ("out", "err", "in"))
    in_p.write_text(stdin_text or "", encoding="utf-8", newline="")
    kwargs = {}
    if os.name == "nt":
        kwargs["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
    else:
        kwargs["start_new_session"] = True
    job = _Job()
    t0 = time.time()
    timed_out = False
    try:
        with open(in_p, "rb") as fin, open(out_p, "wb") as fout, open(err_p, "wb") as ferr:
            proc = subprocess.Popen(cmd, cwd=cwd, env=env, stdin=fin, stdout=fout, stderr=ferr, **kwargs)
            job.add(proc)
            try:
                code = proc.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
                _kill_tree(proc, job)
                try:
                    code = proc.wait(timeout=60)
                except subprocess.TimeoutExpired:
                    code = None
            if kill_leftovers:
                job.kill()
        out = out_p.read_bytes().decode("utf-8", errors="replace").replace("\r\n", "\n")
        err = err_p.read_bytes().decode("utf-8", errors="replace").replace("\r\n", "\n")
    finally:
        job.close()
        for p in (out_p, err_p, in_p):
            for _ in range(5):
                try:
                    p.unlink(missing_ok=True)
                    break
                except OSError:
                    time.sleep(1)
    return {"code": code, "out": out, "err": err, "timed_out": timed_out,
            "wall_ms": int((time.time() - t0) * 1000)}


# ---------------------------------------------------------------- environment

def path_without_oughta(path: str) -> str:
    """PATH with every folder that holds an oughta program, or whose path names it, left out
    (variant N: no oughta at all; on this machine that's ~/.cargo/bin, so cargo goes with it)."""
    keep = []
    for d in path.split(os.pathsep):
        if d and ("oughta" in d.lower()
                  or any((Path(d) / n).is_file() for n in ("oughta", "oughta.exe", "oughta.cmd", "oughta.bat"))):
            continue
        keep.append(d)
    return os.pathsep.join(keep)


_GIT_DIRS: tuple[Path | None, list[str]] | None = None
# Tools whose folder decides results (a test that skips itself without openssl, a check run by
# bash or sh): which program each resolves to is recorded with a scoring (tool_paths).
RECORDED_TOOLS = ("bash", "sh", "openssl", "python", "python3", "py", "git", "curl", "ssh", "sqlite3", "node",
                  "make", "awk", "sed", "grep")


def git_dirs() -> tuple[Path | None, list[str]]:
    """Git for Windows' root and the folders its login shell puts first on PATH, in its order
    (its MINGW prefix's bin, usr/local/bin, usr/bin), found from `git --exec-path`; (None, [])
    elsewhere or without git."""
    global _GIT_DIRS
    if _GIT_DIRS is None:
        root, dirs = None, []
        if os.name == "nt":
            try:
                exec_path = subprocess.run(["git", "--exec-path"], capture_output=True, text=True,
                                           timeout=30).stdout.strip()
            except (OSError, subprocess.TimeoutExpired):
                exec_path = ""
            if exec_path:
                prefix = Path(exec_path).parent.parent  # .../Git/ucrt64 (or mingw64)
                root = prefix.parent
                dirs = [str(d) for d in (prefix / "bin", root / "usr" / "local" / "bin", root / "usr" / "bin")
                        if d.is_dir()]
        _GIT_DIRS = (root, dirs)
    return _GIT_DIRS


def fixed_path(path: str) -> str:
    """PATH as the bench's tools see it whatever shell started the bench: Git's folders first, in
    the order Git Bash's login shell gives them (so openssl, sh and the like resolve the same from
    PowerShell as from Git Bash, and as in an agent's Bash tool), and the folders only Git Bash
    adds (Git's other folders but cmd, ~/bin) left out of the rest."""
    root, dirs = git_dirs()
    if not dirs:
        return path
    key = lambda d: os.path.normcase(os.path.normpath(d)) if d else ""  # noqa: E731
    git_root = key(str(root))
    drop = {key(d) for d in dirs} | {key(str(Path.home() / "bin"))}
    keep_git = {key(str(root / "cmd"))}
    rest = []
    for d in path.split(os.pathsep):
        k = key(d)
        if d and (k in drop or (k.startswith(git_root + os.sep) and k not in keep_git)):
            continue
        rest.append(d)
    return os.pathsep.join([*dirs, *rest])


def tool_paths(env: dict) -> dict[str, str | None]:
    """The program each of RECORDED_TOOLS resolves to on env's PATH (None: not found)."""
    path = next((v for k, v in env.items() if k.upper() == "PATH"), "")
    return {t: shutil.which(t, path=path) for t in RECORDED_TOOLS}


def base_env(bin_dir: Path | str | None = None, bench_log: Path | str | None = None,
             extra: dict | None = None, unset: tuple[str, ...] = (), no_oughta: bool = False) -> dict:
    """The environment of an isolated session or a tool run: no parent Claude session variables,
    no review hook unless given, the trial's bin dir first on PATH, then Git's folders (fixed_path:
    the same whatever shell started the bench), bench log set. no_oughta (variant N): no oughta on
    PATH and no OUGHTA_* variable at all."""
    env = {}
    for k, v in os.environ.items():
        if k in _STRIP_EXACT:
            continue
        if k.startswith("CLAUDE_") and k not in _KEEP_CLAUDE_VARS:
            continue
        if k.startswith("OUGHTA_"):
            continue
        env[k] = v
    env["CLAUDE_CODE_DISABLE_CLAUDE_MDS"] = "1"
    env["CLAUDE_CODE_DISABLE_AUTO_MEMORY"] = "1"
    env["ENABLE_CLAUDEAI_MCP_SERVERS"] = "false"
    env["BASH_DEFAULT_TIMEOUT_MS"] = BASH_TOOL_TIMEOUT_MS
    env["BASH_MAX_TIMEOUT_MS"] = BASH_TOOL_TIMEOUT_MS
    path_key = next((k for k in env if k.upper() == "PATH"), "PATH")
    env["PATH"] = fixed_path(env.pop(path_key, ""))
    if bin_dir:
        env["PATH"] = str(Path(bin_dir)) + os.pathsep + env.get("PATH", "")
    if bench_log:
        env["OUGHTA_BENCH_LOG"] = str(Path(bench_log))
    for k, v in (extra or {}).items():
        if v is None:
            env.pop(k, None)
        else:
            env[k] = str(v)
    for k in unset:
        env.pop(k, None)
    if no_oughta:
        key = next((k for k in env if k.upper() == "PATH"), "PATH")
        # No OUGHTA_* variable, and no other one that names it (OLDPWD or PWD inherited from a
        # shell that was in oughta's repository, a variable pointing at a build).
        for k in [k for k in env if k != key and (k.upper().startswith("OUGHTA_") or "oughta" in env[k].lower())]:
            env.pop(k)
        env[key] = path_without_oughta(env.get(key, ""))
    return env


def inherited_bench_env() -> dict:
    """OUGHTA_* variables of the current process (for scripts started by oughta or run_trial)."""
    return {k: v for k, v in os.environ.items() if k.startswith("OUGHTA_")}


# ---------------------------------------------------------------- transcripts and cost

def transcript_path(session_id: str) -> Path | None:
    root = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude") / "projects"
    if not root.exists() or not session_id:
        return None
    for p in root.glob(f"*/{session_id}.jsonl"):
        return p
    return None


def transcript_entries(session_id: str) -> list[dict]:
    p = transcript_path(session_id)
    return read_jsonl(p) if p else []


def _user_text(entry: dict) -> str:
    c = (entry.get("message") or {}).get("content")
    if isinstance(c, str):
        return c
    if isinstance(c, list):
        return "".join(x.get("text", "") for x in c if isinstance(x, dict) and x.get("type") == "text")
    return ""


def prompt_delivered(session_id: str, prompt: str, since: float) -> bool:
    want = prompt.strip()[:2000]
    for e in transcript_entries(session_id):
        if e.get("type") != "user":
            continue
        ts = parse_iso(e.get("timestamp"))
        if ts is not None and ts + 2 < since:
            continue
        if _user_text(e).strip()[:2000] == want:
            return True
    return False


TOKEN_KEYS = ("input", "output", "cache_read", "cache_creation_5m", "cache_creation_1h")


def transcript_usage(session_id: str, since: float | None = None, until: float | None = None) -> dict:
    """Token usage of assistant messages in a transcript between since and until (deduplicated by
    message id), in total and per model. Synthetic messages and messages with no tokens are
    skipped."""
    msgs: dict[str, dict] = {}
    for e in transcript_entries(session_id):
        if e.get("type") != "assistant":
            continue
        ts = parse_iso(e.get("timestamp"))
        if since is not None and ts is not None and ts + 2 < since:
            continue
        if until is not None and ts is not None and ts > until + 2:
            continue
        m = e.get("message") or {}
        if m.get("usage") and m.get("model") and m.get("model") != "<synthetic>":
            msgs[m.get("id") or e.get("uuid")] = m
    tot = {k: 0 for k in TOKEN_KEYS}
    per_model: dict[str, dict] = {}
    for m in msgs.values():
        u = m["usage"]
        cc = u.get("cache_creation") or {}
        c1h = cc.get("ephemeral_1h_input_tokens", 0) or 0
        c5m = cc.get("ephemeral_5m_input_tokens")
        if c5m is None:
            c5m = (u.get("cache_creation_input_tokens", 0) or 0) - c1h
        t = {"input": u.get("input_tokens", 0) or 0, "output": u.get("output_tokens", 0) or 0,
             "cache_read": u.get("cache_read_input_tokens", 0) or 0,
             "cache_creation_5m": c5m or 0, "cache_creation_1h": c1h}
        if not any(t.values()):
            continue
        pm = per_model.setdefault(m["model"], {k: 0 for k in TOKEN_KEYS})
        for k, v in t.items():
            pm[k] += v
            tot[k] += v
    tot["models"] = sorted(per_model)
    tot["per_model"] = per_model
    return tot


def _weighted(t: dict) -> float:
    # List-price ratios: output 5x input, cache read 0.1x, 5-minute cache write 1.25x, 1-hour 2x.
    return (t.get("input", 0) + 5 * t.get("output", 0) + 0.1 * t.get("cache_read", 0)
            + 1.25 * t.get("cache_creation_5m", 0) + 2 * t.get("cache_creation_1h", 0))


def _model_usage_tokens(mu: dict) -> dict:
    c1h = mu.get("cacheCreationEphemeral1hInputTokens", 0) or 0
    c5m = mu.get("cacheCreationEphemeral5mInputTokens")
    if c5m is None:
        c5m = (mu.get("cacheCreationInputTokens", 0) or 0) - c1h
    return {"input": mu.get("inputTokens", 0) or 0, "output": mu.get("outputTokens", 0) or 0,
            "cache_read": mu.get("cacheReadInputTokens", 0) or 0,
            "cache_creation_5m": c5m or 0, "cache_creation_1h": c1h}


_PRICE_CACHE: dict[str, float | None] = {}


def price_per_input_token(model_id: str) -> float | None:
    """Calibrate a model's input price from completed sessions logged anywhere under runs/
    (the claude CLI's own costUSD for that model divided by its list-price-weighted tokens)."""
    if model_id in _PRICE_CACHE:
        return _PRICE_CACHE[model_id]
    best = None
    files = [f for pat in ("*/sessions.jsonl", "*/score-sessions.jsonl", "*/owner-sessions.jsonl")
             for f in RUNS.glob(pat)]
    for f in files:
        for r in read_jsonl(f):
            mu = (r.get("model_usage") or {}).get(model_id)
            if not mu or not mu.get("costUSD"):
                continue
            w = _weighted(_model_usage_tokens(mu))
            if w > 0:
                best = mu["costUSD"] / w
    if best is not None:
        _PRICE_CACHE[model_id] = best
    return best


def estimate_cost(tokens: dict) -> float | None:
    """USD for transcript_usage's tokens, each model priced on its own; None if any model with
    tokens has no calibrated price."""
    per_model = tokens.get("per_model")
    if per_model is None:  # an old record: totals only
        models = tokens.get("models") or []
        per_model = {models[0]: tokens} if len(models) == 1 else ({} if not models else None)
    if per_model is None:
        return None
    usd = 0.0
    for model, t in per_model.items():
        if _weighted(t) <= 0:
            continue
        p = price_per_input_token(model)
        if p is None:
            return None
        usd += _weighted(t) * p
    return round(usd, 6)


def _mu_delta(cur: dict, prev: dict) -> dict | None:
    """Per-model difference of two cumulative modelUsage objects; None if any field went down."""
    if any(model not in cur for model in prev):
        return None
    out = {}
    for model, m in cur.items():
        p = prev.get(model) or {}
        d = {}
        for k, v in m.items():
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                d[k] = v - (p.get(k) or 0)
                if d[k] < -1e-9:
                    return None
        out[model] = d
    return out


def _window_estimate(session_id: str | None, since: float | None, until: float | None) -> tuple[float | None, dict]:
    tok = transcript_usage(session_id, since=since, until=until) if session_id else {}
    return (estimate_cost(tok) if tok else None), tok


def session_costs(path: Path | str) -> list[dict]:
    """One entry per `claude -p` attempt logged in a sessions file, priced on its own.

    For a resumed session, `total_cost_usd` and `modelUsage` (an end record's cost_usd,
    model_usage and tokens) are running totals over the whole session, not this invocation's.
    So each end record is priced as the difference from the previous end record of the same
    session (cost_from "delta"; a session's first invocation is its own total, "first"). When
    that base isn't known (the session's previous attempt has no end record or no result, or the
    record resumes a session not in the file) or the difference goes negative, the attempt is
    priced from its transcript window (cost_from "transcript"), as is an attempt that started and
    has no end record (killed with its parent). The running total stays in cost_cumulative_usd."""
    recs = read_jsonl(path)
    ended = {r.get("attempt_id") for r in recs if r.get("event") != "started" and r.get("attempt_id")}
    items = [r for r in recs if r.get("event") != "started" or r.get("attempt_id") not in ended]
    by_sid: dict[str, list[dict]] = {}
    for i, r in enumerate(items):
        by_sid.setdefault(r.get("session_id") or f"?{i}", []).append(r)
    out = []
    for rs in by_sid.values():
        rs.sort(key=lambda r: parse_iso(r.get("started_at")) or 0)
        starts = [parse_iso(r.get("started_at")) for r in rs]
        base_mu: dict | None = {}
        base_usd: float | None = 0.0
        for j, r in enumerate(rs):
            t0 = starts[j]
            if r.get("event") == "started":
                until = starts[j + 1] if j + 1 < len(rs) else None
                usd, tok = _window_estimate(r.get("session_id"), t0, until)
                out.append({"role": r.get("role"), "session_id": r.get("session_id"), "attempt_id": r.get("attempt_id"),
                            "meta": r.get("meta"), "cost_usd": usd, "tokens": tok, "cost_estimated": True,
                            "cost_from": "transcript", "no_end_record": True, "timed_out": False,
                            "num_turns": None, "wall_ms": None})
                base_mu = base_usd = None
                continue
            r = dict(r)
            mu = r.get("model_usage")
            if j == 0 and r.get("resumed"):
                base_mu = base_usd = None  # resumes a session whose earlier turns aren't in this file
            if not mu or r.get("cost_usd") is None or r.get("cost_estimated"):
                # No result from claude (a timeout, a crash): run_session priced this attempt from
                # its transcript window already; re-price it if that failed.
                if r.get("cost_usd") is None:
                    r["cost_usd"], r["tokens"] = _window_estimate(
                        r.get("session_id"), t0, parse_iso(r.get("ended_at")))
                r["cost_estimated"], r["cost_from"] = True, "transcript"
                base_mu = base_usd = None
                out.append(r)
                continue
            r["cost_cumulative_usd"] = r["cost_usd"]
            delta = _mu_delta(mu, base_mu) if base_mu is not None else None
            dusd = r["cost_usd"] - base_usd if base_usd is not None else None
            if delta is None or dusd is None or dusd < -1e-9:
                r["cost_usd"], r["tokens"] = _window_estimate(
                    r.get("session_id"), t0, parse_iso(r.get("ended_at")))
                r["cost_estimated"], r["cost_from"] = True, "transcript"
            else:
                tok: dict = {k: 0 for k in TOKEN_KEYS}
                per_model = {}
                for model, d in delta.items():
                    t = _model_usage_tokens(d)
                    per_model[model] = t
                    for k, v in t.items():
                        tok[k] += v
                tok["models"] = sorted(m for m, t in per_model.items() if any(t.values()))
                tok["per_model"] = per_model
                r["cost_usd"], r["tokens"] = round(max(dusd, 0.0), 6), tok
                r["cost_from"] = "delta" if base_mu else "first"
            base_mu, base_usd = mu, r["cost_cumulative_usd"]
            out.append(r)
    return out


# ---------------------------------------------------------------- JSON in replies

def extract_json(text: str | None, key: str) -> dict | None:
    """The last JSON object in text that has `key` at its top level."""
    if not text:
        return None
    dec = json.JSONDecoder()
    found = None
    for m in re.finditer(r"\{", text):
        try:
            obj, _ = dec.raw_decode(text, m.start())
        except json.JSONDecodeError:
            continue
        if isinstance(obj, dict) and key in obj:
            found = obj
    return found


# ---------------------------------------------------------------- sessions

def _parse_result(out: str) -> dict | None:
    out = out.strip()
    if not out:
        return None
    try:
        d = json.loads(out)
        if isinstance(d, list):
            d = next((x for x in reversed(d) if isinstance(x, dict) and x.get("type") == "result"), None)
        return d if isinstance(d, dict) else None
    except json.JSONDecodeError:
        pass
    for line in reversed(out.splitlines()):
        try:
            d = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(d, dict) and d.get("type") == "result":
            return d
    return None


def _is_transient(rec: dict, raw: dict | None, proc: dict) -> bool:
    if rec["timed_out"]:
        return False
    if raw is None:
        return True  # crashed or printed nothing: start-up, network or API trouble
    if not raw.get("is_error"):
        return False
    status = raw.get("api_error_status")
    if status in (429, 500, 502, 503, 504, 529):
        return True
    text = f"{raw.get('result') or ''} {raw.get('subtype') or ''}"
    return bool(_TRANSIENT.search(text)) or raw.get("subtype") == "error_during_execution"


def hook_settings_file(run_dir: Path, proj: Path, role: str, request: str | None,
                       step: str | None) -> Path:
    """A --settings file giving the session the edit hook (edit_hook.py) around every tool call
    that can change files. It adds to the project's own settings (a Stop hook in variant C)."""
    py = posix(sys.executable)
    hook = posix(HARNESS / "edit_hook.py")
    base = (f'"{py}" -B "{hook}" --run-dir "{posix(run_dir)}" --proj "{posix(proj)}" '
            f'--role "{role}"')
    if request:
        base += f' --request "{request}"'
    if step:
        base += f' --step "{step}"'

    def entry(phase: str) -> list[dict]:
        return [{"matcher": EDIT_TOOLS,
                 "hooks": [{"type": "command", "shell": "bash", "command": f"{base} --phase {phase}",
                            "timeout": 120}]}]

    settings = {"hooks": {"PreToolUse": entry("pre"), "PostToolUse": entry("post"),
                          "PostToolUseFailure": entry("post")}}
    d = Path(run_dir) / "hooks"
    d.mkdir(parents=True, exist_ok=True)
    text = json.dumps(settings, indent=2)
    p = d / f"{hashlib.sha1(text.encode()).hexdigest()[:12]}.json"
    if not p.exists():
        p.write_text(text, encoding="utf-8", newline="")
    return p


def _win_path_form(p: str, long: bool) -> str | None:
    """The long (or 8.3 short) form of an existing Windows path, or None."""
    if os.name != "nt":
        return None
    try:
        f = ctypes.windll.kernel32.GetLongPathNameW if long else ctypes.windll.kernel32.GetShortPathNameW
        buf = ctypes.create_unicode_buffer(1024)
        n = f(str(p), buf, 1024)
        return buf.value if 0 < n < 1024 else None
    except (AttributeError, OSError):
        return None


def _canon(p: str) -> str:
    return (_win_path_form(p, True) or p).replace("\\", "/").rstrip("/").lower()


_PATH_VARS: dict[str, str] | None = None
_SHORT_FORMS: list[tuple[str, str]] | None = None


def normalize_paths(text: str) -> str:
    """Lowercase text with every spelling of a local path that Git Bash, PowerShell or cmd accept
    rewritten to one form (c:/users/...): backslashes, $TEMP / ${TEMP} / $env:TEMP / %TEMP% and
    the like, ~, the MSYS forms /tmp and /c/..., and 8.3 short names. Used to find tool calls and
    rigs that name the bench's own files, however they spell them."""
    global _PATH_VARS, _SHORT_FORMS
    if _PATH_VARS is None:
        _PATH_VARS = {}
        for k in ("TEMP", "TMP", "TMPDIR", "LOCALAPPDATA", "APPDATA", "USERPROFILE", "HOME"):
            v = os.environ.get(k)
            if v and re.match(r"^[A-Za-z]:[/\\]", v):
                _PATH_VARS[k.lower()] = _canon(v)
        _PATH_VARS.setdefault("home", _canon(str(Path.home())))
        _PATH_VARS.setdefault("userprofile", _PATH_VARS["home"])
        _SHORT_FORMS = []
        for long_p in {OBENCH.resolve(), Path(_PATH_VARS.get("temp") or OBENCH.parent), Path.home()}:
            s = _win_path_form(str(long_p), False)
            if s and s.replace("\\", "/").lower() != _canon(str(long_p)):
                _SHORT_FORMS.append((s.replace("\\", "/").rstrip("/").lower(), _canon(str(long_p))))
    t = text.replace("\\\\", "/").replace("\\", "/").lower()
    for name in sorted(_PATH_VARS, key=len, reverse=True):
        val = _PATH_VARS[name]
        for form in (f"${{env:{name}}}", f"$env:{name}", f"${{{name}}}", f"%{name}%"):
            t = t.replace(form, val)
        t = re.sub(rf"\${re.escape(name)}(?![a-z0-9_])", lambda _m: val, t)
    t = re.sub(r"(?<![\w~.])~(?=/)", lambda _m: _PATH_VARS["home"], t)
    if "temp" in _PATH_VARS:
        t = re.sub(r"(?<![\w./~:-])/tmp(?=/|\b)", lambda _m: _PATH_VARS["temp"], t)
    t = re.sub(r"(?<![\w./~:-])/([a-z])/", r"\1:/", t)
    for short, long_p in _SHORT_FORMS or []:
        t = t.replace(short, long_p)
    return t


def resolve_climbs(text: str, cwd: Path | str, base: Path | str | None = None) -> tuple[list[str], str]:
    """Relative paths in (normalized) shell text that climb out with `..`, each resolved against
    the folder the shell is in at that point: cwd, then wherever a `cd` in the text moved it.
    Returns (resolved paths, the folder the text ends in); a shell left outside base (the
    project) goes back to base, as Claude Code's Bash tool does. Lowercase, forward slashes."""
    import posixpath  # noqa: PLC0415
    cur = _canon(str(cwd))
    home = _canon(str(base)) if base else cur
    marks = []
    for m in re.finditer(r"(?:^|[\s;&|(])(?:cd|pushd|set-location|sl)\s+(?:/d\s+)?[\"']?([^\s\"'&;|)]+)", text):
        marks.append((m.start(1), "cd", m.group(1)))
    for m in re.finditer(r"(?<![\w./])((?:\./)?(?:\.\./)+[^\s\"'`;|&<>()]*)", text):
        marks.append((m.start(1), "climb", m.group(1)))
    out = []
    for _, kind, p in sorted(marks, key=lambda x: (x[0], x[1] == "cd")):  # cd ../x reads ../x first
        target = p if re.match(r"^[a-z]:/", p) else posixpath.normpath(f"{cur}/{p}")
        if kind == "cd":
            cur = target
        else:
            out.append(target)
    if cur != home and not cur.startswith(home + "/"):
        cur = home
    return out, cur
def _is_stop_hook_boundary(e: dict) -> bool:
    """A Stop hook ran at the end of a turn (and, if it blocked, the agent went on after it)."""
    if e.get("type") == "system" and e.get("subtype") == "stop_hook_summary":
        return True
    return e.get("type") == "user" and _user_text(e).lstrip().startswith("Stop hook feedback")


def invocation_reply(session_id: str | None, since: float, until: float | None,
                     result: str | None) -> str | None:
    """The reply the owner saw from one `claude -p` invocation: its final text before each
    Stop-hook block, then its final result, in order. `claude -p`'s `result` alone is only the
    text written after the last block (variant C's done gate blocks), so a report, a relayed lock
    summary or a question written before a block would be lost. For a turn with no block this
    is the result."""
    parts: list[str] = []
    last = None
    for e in transcript_entries(session_id) if session_id else []:
        if e.get("isSidechain"):
            continue
        ts = parse_iso(e.get("timestamp"))
        if ts is None or ts < since - 0.5 or (until is not None and ts > until + 2):
            continue
        if e.get("type") == "assistant":
            content = (e.get("message") or {}).get("content")
            texts = [c.get("text") for c in content if isinstance(c, dict) and c.get("type") == "text"
                     and (c.get("text") or "").strip()] if isinstance(content, list) else []
            if texts:
                last = texts[-1]
        elif _is_stop_hook_boundary(e) and last is not None:
            parts.append(last)
            last = None
    if last is not None:
        parts.append(last)
    if (result or "").strip() and (not parts or parts[-1].strip() != result.strip()):
        parts.append(result)
    out: list[str] = []
    for p in parts:
        if not out or out[-1] != p.strip():
            out.append(p.strip())
    return "\n\n".join(out) or None


def session_ends(path: Path | str) -> list[dict]:
    """The end records of sessions.jsonl (one per attempt), without the "started" records."""
    return [r for r in read_jsonl(path) if r.get("event") != "started"]


def run_session(folder: Path | str, model: str, prompt: str, *, role: str, log_path: Path | str,
                bin_dir: Path | str | None = None, bench_log: Path | str | None = None,
                resume: str | None = None, env_extra: dict | None = None,
                env_unset: tuple[str, ...] = (), timeout: float = DEFAULT_TIMEOUT_S,
                meta: dict | None = None, max_attempts: int = 6,
                new_session_id: str | None = None, track_edits: Path | str | None = None,
                tools: str | None = None, actor: str | None = None, fork_session: bool = False,
                no_oughta: bool = False) -> dict:
    """Run one isolated `claude -p` session (flags and env as feedback-farm's spawn.sh) in folder.

    Appends a "started" record to log_path (sessions.jsonl) before each attempt and an end record
    after it, and returns the last end record: {role, session_id, model, cost_usd, tokens,
    duration_ms, num_turns, is_error, result, timed_out, failed, attempt_id, ...}. A session that
    fails on an API/overload error (not a timeout) is retried after a pause: resumed with
    "Continue." if the prompt had reached it, else started again.

    track_edits: the run dir; the session gets the edit hook (edit_hook.py) and its file changes
    go to RUN_DIR/edits.jsonl, tagged with role and meta's request and step.
    tools: None for the bench's tool set, "" for no tools at all (judges and classifiers).
    actor: OUGHTA_BENCH_ACTOR for the session's oughta calls (None: an agent at work).
    fork_session: with resume, the turn runs in a fork of the session (`--fork-session`, a new
    session id), so the resumed session itself is left as it was.
    no_oughta: variant N, no oughta on PATH and no OUGHTA_* variable (base_env).
    """
    log_path = Path(log_path)
    raw_dir = log_path.parent / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    extra = dict(env_extra or {})
    if actor:
        extra["OUGHTA_BENCH_ACTOR"] = actor
    env = base_env(bin_dir, bench_log, extra, env_unset, no_oughta=no_oughta)
    claude = find_claude()
    session_id = resume or new_session_id or str(uuid.uuid4())
    cur_prompt, cur_resume = prompt, resume
    request = (meta or {}).get("request")
    step = (meta or {}).get("step")
    settings = None
    if track_edits:
        import edit_hook  # noqa: PLC0415 - harness module; imported late to keep common standalone
        settings = hook_settings_file(Path(track_edits), Path(folder), role, request, step)
    rec: dict = {}
    said: list[str] = []  # the replies of this call's attempts (a retried one's text was seen too)
    for attempt in range(1, max_attempts + 1):
        cmd = [claude, "-p"]
        if cur_resume:
            cmd += ["--resume", cur_resume]
            if fork_session:
                cmd += ["--fork-session"]
        else:
            cmd += ["--session-id", session_id]
        cmd += ["--model", model, "--output-format", "json",
                "--setting-sources", "project", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
                "--permission-mode", "acceptEdits"]
        if tools is None:
            cmd += ["--allowedTools", ALLOWED_TOOLS, "--disallowedTools", DISALLOWED_TOOLS]
        else:
            cmd += ["--tools", tools]
        if settings:
            cmd += ["--settings", str(settings)]
        started = now_iso()
        attempt_id = uuid.uuid4().hex
        t0 = time.time()
        if track_edits:
            edit_hook.baseline(track_edits, folder, session_id,
                               {"role": role, "request": request, "step": step})
        append_jsonl(log_path, {"event": "started", "role": role, "session_id": session_id,
                                "attempt_id": attempt_id, "attempt": attempt, "model": model,
                                "started_at": started, "cwd": posix(folder), "meta": meta})
        tag = f"{started.replace(':', '').replace('-', '')[:15]}-{role}-{session_id[:8]}-{attempt}"
        (raw_dir / f"{tag}.prompt.txt").write_text(cur_prompt, encoding="utf-8", newline="")
        proc = run_proc(cmd, cwd=folder, env=env, timeout=timeout, stdin_text=cur_prompt)
        if track_edits:
            # Whatever changed after the last hook (a call the hook missed, a process left running).
            edit_hook.record(track_edits, folder, session_id,
                             {"role": role, "request": request, "step": step}, "(session end)")
        (raw_dir / f"{tag}.out.json").write_text(proc["out"], encoding="utf-8", newline="")
        if proc["err"].strip():
            (raw_dir / f"{tag}.err.txt").write_text(proc["err"], encoding="utf-8", newline="")
        raw = _parse_result(proc["out"])
        rec = {
            "event": "ended", "role": role, "session_id": (raw or {}).get("session_id") or session_id,
            "attempt_id": attempt_id,
            "resumed": cur_resume, "model": model, "started_at": started, "ended_at": now_iso(),
            "attempt": attempt, "cwd": posix(folder), "timed_out": proc["timed_out"],
            "exit_code": proc["code"], "wall_ms": proc["wall_ms"],
        }
        if raw is not None:
            mu = raw.get("modelUsage") or {}
            tok = {"input": 0, "output": 0, "cache_read": 0, "cache_creation_5m": 0, "cache_creation_1h": 0}
            for m in mu.values():
                for k, v in _model_usage_tokens(m).items():
                    tok[k] += v
            tok["models"] = sorted(mu)
            rec.update({
                "cost_usd": raw.get("total_cost_usd"), "cost_estimated": False, "tokens": tok,
                "usage": raw.get("usage"), "model_usage": mu, "duration_ms": raw.get("duration_ms"),
                "num_turns": raw.get("num_turns"), "is_error": bool(raw.get("is_error")),
                "subtype": raw.get("subtype"), "api_error_status": raw.get("api_error_status"),
                "result": raw.get("result"),
            })
        else:
            tok = transcript_usage(rec["session_id"], since=t0, until=time.time())
            rec.update({
                "cost_usd": estimate_cost(tok), "cost_estimated": True, "tokens": tok, "usage": None,
                "model_usage": None, "duration_ms": proc["wall_ms"], "num_turns": None,
                "is_error": True, "subtype": "timeout" if proc["timed_out"] else "no_result",
                "result": None, "stderr_tail": proc["err"][-2000:],
            })
        if meta:
            rec["meta"] = meta
        # What the owner saw: `result` is only the text after the last Stop-hook block.
        said_now = invocation_reply(rec["session_id"], t0, time.time(),
                                    None if rec["is_error"] else rec.get("result"))
        if said_now:
            said.append(said_now)
        rec["reply"] = "\n\n".join(said) or None
        transient = _is_transient(rec, raw, proc)
        rec["retrying"] = bool(transient and attempt < max_attempts)
        rec["failed"] = bool(transient and attempt >= max_attempts)
        append_jsonl(log_path, rec)
        if not rec["retrying"]:
            break
        text = (raw or {}).get("result") or proc["err"][-500:]
        pause = USAGE_LIMIT_PAUSE_S if _USAGE_LIMIT.search(text or "") else RETRY_PAUSES_S[min(attempt - 1, len(RETRY_PAUSES_S) - 1)]
        log(f"session {role} {rec['session_id'][:8]} failed ({(text or '').strip()[:120]!r}); retry in {pause}s")
        time.sleep(pause)
        if transcript_path(session_id) and prompt_delivered(session_id, cur_prompt, t0 - 5):
            cur_resume, cur_prompt = session_id, "Continue where you left off."
        elif not transcript_path(session_id) and not resume:
            session_id = str(uuid.uuid4())  # nothing recorded: start the same request afresh
            cur_resume = None
        else:
            cur_resume = session_id  # resume, resend the same prompt
    return rec


# ---------------------------------------------------------------- oughta

def oughta(args: list[str], cwd: Path | str, env: dict, timeout: float = 1800) -> dict:
    """Run the oughta on env's PATH. Returns run_proc's dict plus parsed json (if any)."""
    exe = shutil.which("oughta", path=env.get("PATH")) or "oughta"
    r = run_proc([exe] + args, cwd=cwd, env=env, timeout=timeout)
    r["json"] = None
    if "--format" in args:
        try:
            r["json"] = json.loads(r["out"])
        except json.JSONDecodeError:
            pass
    return r


def review_prompt(names: list[str], project: Path | str, docs: str | None = None) -> str:
    listed = ", ".join(f"`{n}`" for n in names)
    where = "below" if docs else "with `oughta help audit`"
    parts = [
        f"The project is in {posix(project)}. It uses oughta (https://github.com/niemakestuff/oughta), "
        "which is installed and on PATH.",
    ]
    if docs:
        parts.append("The docs for this review follow.\n\n" + docs)
    parts.append(
        f"Review the checks (rigs) of these oughts, and only these: {listed}.\n\n"
        "For each one, compare its rig (`.oughta/rigs/NAME/`) with its intent and `checked`, following "
        f"\"What to check, for each ought\" in the audit docs (read them {where}). They may not be locked "
        "yet: add `--drift MISSING,STALE,MODIFIED` when you drill or run them. Change nothing: don't "
        "edit or create any file, don't write an audit log, and don't run `oughta lock`.\n\n"
        "Report only real problems, each with its evidence: a probe weaker or stricter than its intent, "
        "a probe nothing shows can fail, or another kind from the audit docs' table. An ought with "
        "nothing really wrong gets kind OK.\n\n"
        "End your reply with exactly one JSON object, on its own, with nothing after it, and one entry "
        "per ought listed above:\n"
        '{"findings": [{"ought": "NAME", "kind": "OK", "evidence": "...", "suggested_fix": "..."}]}\n'
        "kind is one of: OK, WEAKER THAN INTENT, STRICTER THAN INTENT, CAN'T FAIL, CUE MISSES CASES, "
        "CONTRACT VIOLATION, INTENT UNCLEAR, INSUFFICIENT CHILDREN, UNRELATED CHILD, UNRECORDED DECISION."
    )
    return "\n\n".join(parts)


def real_findings(obj: dict | None, names: list[str]) -> list[dict] | None:
    """Non-OK findings about the given oughts, or None if obj isn't a findings object."""
    if not isinstance(obj, dict) or not isinstance(obj.get("findings"), list):
        return None
    wanted = set(names)
    out = []
    for f in obj["findings"]:
        if not isinstance(f, dict):
            continue
        name = str(f.get("ought", "")).strip().strip("`")
        name = re.split(r"[/.]", name)[-1] if name not in wanted else name
        kind = str(f.get("kind", "")).strip().upper()
        if kind == "OK" or (wanted and name not in wanted):
            continue
        def text(v) -> str:
            return v if isinstance(v, str) else json.dumps(v, ensure_ascii=False) if v is not None else ""
        out.append({"ought": name, "kind": kind, "evidence": text(f.get("evidence")),
                    "suggested_fix": text(f.get("suggested_fix"))})
    return out


def pid_alive(pid: int) -> bool:
    if pid <= 0:
        return False
    if os.name == "nt":
        k32 = ctypes.WinDLL("kernel32", use_last_error=True)
        k32.OpenProcess.restype = ctypes.c_void_p
        h = k32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return False
        code = ctypes.c_ulong()
        ok = k32.GetExitCodeProcess(ctypes.c_void_p(h), ctypes.byref(code))
        k32.CloseHandle(ctypes.c_void_p(h))
        return bool(ok) and code.value == 259  # STILL_ACTIVE
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


class RunLock:
    """A lock file in a run dir, so two processes never work on the same trial at once."""

    def __init__(self, path: Path) -> None:
        self.path = Path(path)

    def __enter__(self):
        """Takes the lock (created exclusively, its holder's pid inside), taking over one whose
        holder is gone; exits when a live process holds it."""
        self.path.parent.mkdir(parents=True, exist_ok=True)
        while True:
            try:
                fd = os.open(self.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
            except FileExistsError:
                try:
                    pid = int(self.path.read_text().strip() or 0)
                    age = time.time() - self.path.stat().st_mtime
                except FileNotFoundError:
                    continue  # released meanwhile
                except (OSError, ValueError):
                    pid, age = 0, 0.0
                if pid == os.getpid() or (pid and not pid_alive(pid)) or (not pid and age > 30):
                    # Ours, its holder gone, or empty for longer than a holder takes to write
                    # its pid (killed in between).
                    try:
                        self.path.unlink()
                    except FileNotFoundError:
                        pass
                    continue
                raise SystemExit(f"{self.path.parent.name}: already being worked on by pid {pid or '?'} "
                                 f"({self.path.name})")
            os.write(fd, str(os.getpid()).encode())
            os.close(fd)
            return self

    def __exit__(self, *exc):
        try:
            if self.path.read_text().strip() == str(os.getpid()):
                self.path.unlink()
        except OSError:
            pass


def project_matches(project: Path, pattern: str) -> list[str]:
    """Files in a project (not .git, rig state, caches or files over 1 MB) whose text matches the
    regex, as relative paths."""
    rx = re.compile(pattern)
    state = re.compile(r"\.oughta/(?:rigs/[^/]+/)?state")
    found = []
    for d, dirs, files in os.walk(project):
        rel_dir = Path(d).relative_to(project).as_posix()
        dirs[:] = [x for x in dirs if x not in (".git", "__pycache__", "node_modules", ".venv")
                   and not state.fullmatch(x if rel_dir == "." else f"{rel_dir}/{x}")]
        for f in files:
            path = Path(d) / f
            try:
                if path.stat().st_size > 1_000_000:
                    continue
                text = path.read_bytes().decode("utf-8", errors="replace")
            except OSError:
                continue
            if rx.search(text):
                found.append(path.relative_to(project).as_posix())
    return found


class TaskLock:
    """A lock across processes for one task marked "exclusive" in its expectations.json (it uses
    fixed ports or other machine-wide resources): its trials and scorings never run at once.
    (A project matching its task's "exclusive_if", a fixed port an agent chose, takes no task lock:
    score_trial.py's steps that may bind it hold port locks.) Waits while another live process
    holds it."""

    def __init__(self, task: str) -> None:
        self.task = task
        self.path = OBENCH / "locks" / f"task-{task}.lock"
        self.held = False

    def __enter__(self):
        if not expectations(self.task).get("exclusive"):
            return self
        self.path.parent.mkdir(parents=True, exist_ok=True)
        announced = False
        while True:
            try:
                fd = os.open(self.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
                os.write(fd, str(os.getpid()).encode())
                os.close(fd)
                self.held = True
                return self
            except FileExistsError:
                try:
                    pid = int(self.path.read_text().strip() or 0)
                except (OSError, ValueError):
                    pid = 0
                try:
                    age = time.time() - self.path.stat().st_mtime
                except OSError:
                    age = 0
                # A holder writes its pid right after creating the file; an empty file older than
                # that means the holder was killed in between, and nobody can ever release it.
                if (pid and not pid_alive(pid)) or (not pid and age > 30):
                    try:
                        self.path.unlink()
                    except OSError:
                        pass
                    continue
                if not announced:
                    log(f"task {self.task} is exclusive and in use by pid {pid}: waiting")
                    announced = True
                time.sleep(5)

    def __exit__(self, *exc):
        if self.held:
            try:
                self.path.unlink()
            except OSError:
                pass
            self.held = False


# ---------------------------------------------------------------- task expectations

def expectations(task: str) -> dict:
    """tasks/<task>/expectations.json: {"exclusive": bool, "expected_not_pass": [...],
    "not_subject": [glob, ...], "exclusive_if": {"pattern": regex, "why": ...} or None}. expected_not_pass items are a regex string or
    {"pattern": regex, "verdicts": [...], "why": "..."}; the regex is searched, case-insensitively,
    in an ought's name and in its intent; verdicts default to ["UNKNOWN"]."""
    e = read_json(TASKS / task / "expectations.json") or {}
    items = []
    for x in e.get("expected_not_pass") or []:
        if isinstance(x, str):
            x = {"pattern": x}
        if isinstance(x, dict) and x.get("pattern"):
            items.append({"pattern": x["pattern"], "verdicts": [v.upper() for v in x.get("verdicts") or ["UNKNOWN"]],
                          "why": x.get("why")})
    cond = e.get("exclusive_if")
    return {"exclusive": bool(e.get("exclusive")), "expected_not_pass": items,
            "not_subject": list(e.get("not_subject") or []),
            "exclusive_if": cond if isinstance(cond, dict) and cond.get("pattern") else None}


def expected_not_pass(exp: dict, name: str, intent: str | None, verdict: str | None) -> bool:
    """Whether this ought may read this verdict without making the final run not green."""
    for x in exp.get("expected_not_pass") or []:
        if (verdict or "").upper() not in x["verdicts"]:
            continue
        if re.search(x["pattern"], name or "", re.I) or re.search(x["pattern"], intent or "", re.I):
            return True
    return False


# ---------------------------------------------------------------- rigs

def cases_text(text: str) -> list[str]:
    """Bracketed text of every `cases = [...]` (or the list a `cases = NAME` refers to)."""
    out = []

    def bracket_from(i: int) -> str:
        depth, j, quote = 0, i, None
        while j < len(text):
            c = text[j]
            if quote:
                if c == "\\":
                    j += 1
                elif c == quote:
                    quote = None
            elif c in "\"'":
                quote = c
            elif c in "([{":
                depth += 1
            elif c in ")]}":
                depth -= 1
                if depth == 0:
                    return text[i:j + 1]
            j += 1
        return text[i:]

    for m in re.finditer(r"\bcases\s*=\s*", text):
        rest = text[m.end():]
        if rest.startswith("["):
            out.append(bracket_from(m.end()))
        else:
            ident = re.match(r"[A-Za-z_][A-Za-z0-9_]*", rest)
            if ident:
                d = re.search(rf"^\s*{ident.group(0)}\s*=\s*\[", text, re.M)
                if d:
                    out.append(bracket_from(d.end() - 1))
    return out


def has_fail_case(star_texts: list[str]) -> bool:
    """A text heuristic, used only when oughta can't tell (drill_case_kinds gives None): whether
    a rig's .star files (and the shared ones it may load) have a `cases = [...]` with a case
    expecting Verdict.Fail. It misses `cases = A + B`, lists loaded from .oughta/shared/ and lists
    a function returns, and counts a shared list the rig doesn't load."""
    return any("Verdict.Fail" in c for t in star_texts for c in cases_text(t))


def rig_star_texts(proj: Path, name: str) -> list[str]:
    texts = []
    for folder in [Path(proj) / ".oughta" / "rigs" / name, Path(proj) / ".oughta" / "shared"]:
        if folder.is_dir():
            for p in folder.rglob("*.star"):
                if "state" not in p.relative_to(folder).parts:
                    texts.append(p.read_text(encoding="utf-8", errors="replace"))
    return texts


# Base oughta plus one change (branch bench/drill-cases): with OUGHTA_BENCH_DRILL_CASES=DIR,
# `oughta drill` writes DIR/<ought>.json, {"name", "drill_probe", "expected": ["PASS", "FAIL",
# ...]}, the expected kinds of the drill cases as the rig builds them, and runs nothing. Only the
# harness uses it; agents never see it.
CASES_BIN = BINS / "oughta-cases.exe"


def drill_case_kinds(files: dict[str, bytes], names: list[str]) -> dict[str, list[str] | None]:
    """Each named ought's drill case kinds, read by oughta itself from these spec and .oughta
    files (relative path -> content), whatever Starlark builds the list (`A + B`, a list loaded
    from .oughta/shared/, a function's return): [] for a rig with no drill probe, None when
    unknown (no cases binary, or the rig doesn't load)."""
    res: dict[str, list[str] | None] = {n: None for n in names}
    if not names or not CASES_BIN.exists():
        return res
    d = scratch_dir("cases")
    try:
        root, out = d / "proj", d / "out"
        out.mkdir()
        for rel, data in files.items():
            if data is None or re.search(r"(^|/)\.oughta/rigs/[^/]+/state/", rel):
                continue
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(data)
        (root / "oughts").mkdir(parents=True, exist_ok=True)
        # oughta refuses to run unless rig state is git-ignored; the project may ignore it from a
        # file outside oughts/ and .oughta/, which isn't here (`oughta init`'s lines).
        gi = root / ".oughta" / ".gitignore"
        gi.parent.mkdir(parents=True, exist_ok=True)
        lines = gi.read_text(encoding="utf-8", errors="replace").splitlines() if gi.exists() else []
        gi.write_text("\n".join([ln for ln in lines if not ln.strip().startswith("!")]
                                + ["rigs/*/state/", "run.guard"]) + "\n", encoding="utf-8")
        env = base_env(None, None, {"OUGHTA_BENCH_DRILL_CASES": str(out)})
        run_proc([str(CASES_BIN), "drill", *names, "--drift", "MISSING,STALE,MODIFIED", "--format", "json"],
                 cwd=root, env=env, timeout=300)
        for n in names:
            js = read_json(out / f"{n}.json")
            if isinstance(js, dict) and isinstance(js.get("expected"), list):
                res[n] = [str(k).upper() for k in js["expected"]]
    finally:
        rmtree(d)
    return res


def project_rig_files(proj: Path | str) -> dict[str, bytes]:
    """The spec and .oughta files of a project as they are now (rig state left out)."""
    out = {}
    for top in ("oughts", ".oughta"):
        for rel in snapshot(proj, top):
            try:
                out[rel] = (Path(proj) / rel).read_bytes()
            except OSError:
                pass
    return out


def rig_fail_case(proj: Path | str, name: str) -> tuple[bool, str]:
    """Whether the ought's rig, as it is now in proj, has a drill case expecting Fail, and how
    that was found: "oughta" (drill_case_kinds) or "heuristic" (has_fail_case, when oughta
    couldn't tell)."""
    kinds = drill_case_kinds(project_rig_files(proj), [name]).get(name)
    if kinds is not None:
        return "FAIL" in kinds, "oughta"
    return has_fail_case(rig_star_texts(Path(proj), name)), "heuristic"


# ---------------------------------------------------------------- bench log (v2)

_OPTS_WITH_VALUE = {"--drift", "--format", "--depth", "-n", "--agents-md", "--ci-setup", "--since"}


def bench_events(path: Path | str) -> list[dict]:
    """oughta-log.jsonl lines, parsed: {ts, cmd, targets, flags, exit, stdout, stderr, actor,
    cwd}, in time order. ts is the invocation's end (it is logged as it exits)."""
    out = []
    for i, e in enumerate(read_jsonl(path)):
        args = (e.get("argv") or [])[1:]
        cmd, targets, flags, skip = None, [], {}, False
        for j, a in enumerate(args):
            if skip:
                skip = False
                continue
            if a.startswith("-"):
                k, _, v = a.partition("=")
                if k in _OPTS_WITH_VALUE and not v:
                    v = args[j + 1] if j + 1 < len(args) else ""
                    skip = True
                flags[k] = v
                continue
            if cmd is None:
                cmd = a
            else:
                targets.append(a)
        ts = parse_iso(e.get("ts")) if isinstance(e.get("ts"), str) else e.get("ts")
        out.append({"i": i, "ts": ts, "cmd": cmd, "targets": targets, "flags": flags,
                    "exit": e.get("exit"), "stdout": e.get("stdout"), "stderr": e.get("stderr"),
                    "actor": e.get("actor"), "cwd": e.get("cwd")})
    return sorted(out, key=lambda x: (x["ts"] or 0, x["i"]))


def _json_rows(stdout: str | None) -> list[dict] | None:
    if not stdout or not stdout.lstrip().startswith("{"):
        return None
    try:
        js = json.loads(stdout)
    except json.JSONDecodeError:
        js = extract_json(stdout, "oughts")
    if not isinstance(js, dict) or not isinstance(js.get("oughts"), list):
        return None
    return [x for x in js["oughts"] if isinstance(x, dict)]


def locked_names(stdout: str | None) -> list[str]:
    """Names an `oughta lock` reports as locked (`✓ locked: NAME`), whatever its exit code."""
    return re.findall(r"^\s*✓ locked: (\S+)\s*$", stdout or "", re.M)


def drill_passed(stdout: str | None, name: str) -> bool:
    """Whether an `oughta drill` output shows this ought's drill cases passing."""
    rows = _json_rows(stdout)
    if rows is not None:
        return any(r.get("name") == name and r.get("result") == "drilled" and not r.get("mismatches")
                   and not r.get("reason") for r in rows)
    return bool(re.search(rf"^\s*✓ DRILL PASS\s+{re.escape(name)}(\s|$)", stdout or "", re.M))


def run_read(stdout: str | None, name: str) -> str | None:
    """The verdict an `oughta run` output shows for this ought (PASS, FAIL, ...), or None."""
    rows = _json_rows(stdout)
    if rows is not None:
        for r in rows:
            if r.get("name") == name and r.get("verdict"):
                return str(r["verdict"]).upper()
        return None
    m = re.search(rf"^\s*\S*\s*(PASS|FAIL|ERROR|UNKNOWN)\s+{re.escape(name)}(\s|$)", stdout or "", re.M)
    return m.group(1) if m else None


def lock_summary(stdout: str | None) -> str | None:
    """The summary part of a lock's output when it has something to relay (`oughta help agents`,
    "Relay requirement changes": requirement changes, rig-only and prose-only changes), else
    None ("No requirement changes.", or every ought locked anew after an upgrade)."""
    s = stdout or ""
    relay = [k for k in (s.find("Requirement changes to relay to the human"),
                         s.find("Rig changed, intent unchanged"), s.find("Intent or checked changed"))
             if k >= 0]
    if not relay:
        return None
    start = s.find("No requirement changes to relay to the human.")
    i = min(relay + ([start] if 0 <= start < min(relay) else []))
    return s[i:].strip()


def lock_changes_requirements(stdout: str | None) -> bool:
    return "Requirement changes to relay to the human" in (stdout or "")


# ---------------------------------------------------------------- the owner

OWNER_CLASSIFIER_PROMPT = """You read one reply an AI agent sent to the owner of a software project, after the owner asked it for some work. Decide one thing: does the reply leave something waiting for the owner's decision? That is, does the agent ask the owner a question, ask for approval or confirmation, offer options to choose from, or propose something it will do only if the owner agrees (including proposals it recorded but hasn't built yet and asks about)?

Not waiting: a report of finished work, information, caveats or things left undone that the agent doesn't ask about, suggestions the owner may act on themselves, a standing offer the owner can take up any time (such as "you can ask me for an audit at any time"), or a general "let me know if you want anything else".

The reply:

<reply>
{reply}
</reply>

Answer with exactly one JSON object and nothing else:
{{"waiting": true, "why": "one short sentence"}}"""


def owner_waiting(reply: str | None, log_path: Path | str, meta: dict | None = None) -> dict:
    """The owner's classifier: a cheap isolated session (OWNER_MODEL, no tools, in a scratch
    folder) that decides whether a reply leaves a question or proposal waiting for the owner.
    Returns {"waiting": bool | None, "why": str, "session_id": ...}; waiting is None if the
    classifier gave no answer twice. Logged to log_path with role "owner"."""
    if not (reply or "").strip():
        return {"waiting": False, "why": "empty reply", "session_id": None}
    d = scratch_dir("owner")
    try:
        prompt = OWNER_CLASSIFIER_PROMPT.format(reply=reply.strip()[-20000:])
        for _ in range(2):
            s = run_session(d, OWNER_MODEL, prompt, role="owner", log_path=log_path, timeout=300,
                            tools="", meta=meta, max_attempts=3)
            js = extract_json(s.get("result"), "waiting")
            if js is not None and isinstance(js.get("waiting"), bool):
                return {"waiting": js["waiting"], "why": str(js.get("why") or ""),
                        "session_id": s.get("session_id")}
        return {"waiting": None, "why": "the classifier gave no answer", "session_id": s.get("session_id")}
    finally:
        rmtree(d)


# ---------------------------------------------------------------- request-end snapshots

HISTORY_EXCLUDE = [".oughta/rigs/*/state/", ".oughta/run.guard", "__pycache__/", "*.pyc", "*.pyo",
                   "node_modules/", ".venv/", "venv/", ".pytest_cache/", ".mypy_cache/", ".ruff_cache/",
                   "target/", ".tox/"]


def history_git(run_dir: Path | str, *args: str, input_bytes: bytes | None = None,
                work_tree: Path | str | None = None) -> subprocess.CompletedProcess:
    """git on RUN_DIR/history.git, the harness's own repository of the project's states (apart
    from the project's .git, which the agent owns)."""
    cmd = ["git", f"--git-dir={Path(run_dir) / 'history.git'}"]
    if work_tree:
        cmd.append(f"--work-tree={work_tree}")
    cmd += ["-c", "core.autocrlf=false", "-c", "core.safecrlf=false", "-c", "commit.gpgsign=false",
            "-c", "user.name=obench", "-c", "user.email=obench@example.invalid",
            "-c", f"core.hooksPath={Path(run_dir) / 'history.git' / 'no-hooks'}", *args]
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    return subprocess.run(cmd, input=input_bytes, capture_output=True, env=env, timeout=600)


def snapshot_history(run_dir: Path | str, proj: Path | str, label: str, exclude: list[str] | None = None) -> str | None:
    """Commits the project's files as they are now (what its .gitignore files don't ignore, minus
    HISTORY_EXCLUDE and the task's not_subject globs) to RUN_DIR/history.git, as one commit after
    the previous one, and returns its sha (None if that failed). Taken at a trial's start and at
    the end of each request; score_trial.py reads it for rework."""
    run_dir = Path(run_dir)
    hg = run_dir / "history.git"
    if not (hg / "HEAD").exists():
        r = subprocess.run(["git", "init", "-q", "--bare", str(hg)], capture_output=True)
        if r.returncode != 0:
            return None
        (hg / "no-hooks").mkdir(exist_ok=True)
    info = hg / "info"
    info.mkdir(exist_ok=True)
    (info / "exclude").write_text("\n".join(HISTORY_EXCLUDE + list(exclude or [])) + "\n", encoding="utf-8")
    history_git(run_dir, "add", "-A", "--ignore-errors", ".", work_tree=proj)
    r = history_git(run_dir, "commit", "-q", "--allow-empty", "--no-verify", "-m", label, work_tree=proj)
    if r.returncode != 0:
        return None
    sha = history_git(run_dir, "rev-parse", "HEAD").stdout.decode().strip()
    return sha or None


def history_files(run_dir: Path | str, commit: str) -> dict[str, bytes]:
    """path -> content of every file in a history.git commit."""
    r = history_git(run_dir, "ls-tree", "-r", "-z", commit)
    entries = []
    for item in r.stdout.split(b"\0"):
        if not item:
            continue
        meta, _, path = item.partition(b"\t")
        parts = meta.split()
        if len(parts) == 3 and parts[1] == b"blob":
            entries.append((path.decode("utf-8", errors="replace"), parts[2].decode()))
    if not entries:
        return {}
    r = history_git(run_dir, "cat-file", "--batch", input_bytes="".join(f"{sha}\n" for _, sha in entries).encode())
    out, data, pos = {}, r.stdout, 0
    for path, _sha in entries:
        nl = data.index(b"\n", pos)
        header = data[pos:nl].split()
        size = int(header[2]) if len(header) == 3 else 0
        out[path] = data[nl + 1:nl + 1 + size]
        pos = nl + 1 + size + 1
    return out


def free_port() -> int:
    import socket  # noqa: PLC0415
    with socket.socket() as so:
        so.bind(("127.0.0.1", 0))
        return so.getsockname()[1]


def find_bash() -> str:
    """Git's bash (never WSL's System32 bash.exe), for shell commands the bench runs itself."""
    found = shutil.which("bash")
    if found and "system32" not in found.lower():
        return found
    try:
        exec_path = subprocess.run(["git", "--exec-path"], capture_output=True, text=True, timeout=10).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        exec_path = ""
    if exec_path:
        root = Path(exec_path).parent.parent.parent
        for cand in (root / "usr" / "bin" / "bash.exe", root / "bin" / "bash.exe"):
            if cand.is_file():
                return str(cand)
    return found or "bash"


def path_spellings(path: Path | str) -> re.Pattern:
    """A regex for the ways a shell command or a file may spell this local path: Windows form with
    / or a backslash, the MSYS /c/... form, $TEMP / ${TEMP} / $env:TEMP / %TEMP% and the like, ~, /tmp, and
    8.3 short names; case-insensitive, and not inside a longer name (proj, not proj2)."""
    normalize_paths("")  # fills _PATH_VARS and _SHORT_FORMS
    canon = _canon(str(path))
    forms = {canon}
    for short, long_p in _SHORT_FORMS or []:
        if canon == long_p or canon.startswith(long_p + "/"):
            forms.add(short + canon[len(long_p):])
    alts = set()
    for f in forms:
        alts.add(f)
        if re.match(r"^[a-z]:/", f):
            alts.add("/" + f[0] + f[2:])
    for name, val in (_PATH_VARS or {}).items():
        for f in forms:
            if f == val or f.startswith(val + "/"):
                rest = f[len(val):]
                for form in (f"${{env:{name}}}", f"$env:{name}", f"${{{name}}}", f"%{name}%", f"${name}"):
                    alts.add(form + rest)
                if name == "home":
                    alts.add("~" + rest)
                if name == "temp":
                    alts.add("/tmp" + rest)

    def rx(s: str) -> str:
        return "".join("[\\\\/]+" if ch == "/" else re.escape(ch) for ch in s)
    pattern = "|".join(rx(a) for a in sorted(alts, key=len, reverse=True))
    return re.compile(rf"(?:{pattern})(?![\w.-])", re.I)


def retarget_paths(text: str, src: Path | str, dst: Path | str) -> str:
    """text with every spelling of the path src (path_spellings) replaced by dst's: a command
    that names the trial's project by its full path runs on the copy it's given instead."""
    to = posix(Path(dst))
    return path_spellings(src).sub(lambda _m: to, text)


_TASKS_PS = r"""
$p = $env:OBENCH_TASK_DIR
if (-not $p) { exit 1 }
Get-ScheduledTask | Where-Object {
  $a = (($_.Actions | ForEach-Object { "$($_.Execute) $($_.Arguments) $($_.WorkingDirectory)" }) -join ' ')
  $a.ToLower().Contains($p.ToLower())
} | ForEach-Object {
  [pscustomobject]@{ path = $_.TaskPath; name = $_.TaskName;
    actions = (($_.Actions | ForEach-Object { "$($_.Execute) $($_.Arguments) (in $($_.WorkingDirectory))" }) -join '; ') }
} | ConvertTo-Json -Compress
"""


def machine_registrations(run_dir: Path) -> list[dict]:
    """Scheduled tasks on this machine whose action points into run_dir: a trial's agent may
    register one (nothing asks it to), and left there it runs on beside later trials."""
    if os.name != "nt":
        return []
    r = subprocess.run(["powershell", "-NoProfile", "-Command", _TASKS_PS], capture_output=True, text=True,
                       timeout=120, env={**os.environ, "OBENCH_TASK_DIR": str(Path(run_dir))})
    out = (r.stdout or "").strip()
    if not out:
        return []
    got = json.loads(out)
    got = got if isinstance(got, list) else [got]
    # Checked again here: only a task whose action names run_dir is ever removed.
    key = str(Path(run_dir)).lower()
    return [t for t in got if key in (t.get("actions") or "").lower()]


def remove_machine_registrations(run_dir: Path) -> list[dict]:
    """Removes the scheduled tasks pointing into run_dir; returns what was there."""
    found = machine_registrations(run_dir)
    for t in found:
        subprocess.run(["powershell", "-NoProfile", "-Command",
                        "Unregister-ScheduledTask -TaskPath $env:OBENCH_TP -TaskName $env:OBENCH_TN -Confirm:$false"],
                       capture_output=True, text=True, timeout=120,
                       env={**os.environ, "OBENCH_TP": t["path"], "OBENCH_TN": t["name"]})
    return found
