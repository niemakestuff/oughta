"""Checks edit_hook's kill guards: python harness/test_kill_guard.py (exit 0 when right).
Run from a Claude Code session (the guard finds the session as the nearest claude ancestor)."""
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import edit_hook as e  # noqa: E402

CASES = {
    "taskkill //F //IM python.exe >/dev/null": True, "taskkill /F /IM node.exe": True,
    "taskkill /PID 123 /F": False, "Stop-Process -Name python -Force": True, "Stop-Process -Id 42": False,
    "pkill -f server.py": True, "killall python3": True, "kill $PID": False,
    "Get-Process python | Stop-Process": True, "wmic process where name='python.exe' delete": True,
    "echo hi; grep taskkill notes.md": False, "python -m pytest": False,
}
bad = [(c, want) for c, want in CASES.items()
       if e.kill_by_name({"tool_name": "Bash", "tool_input": {"command": c}}) != want]


def hook_out(cmd: str) -> dict:
    with tempfile.TemporaryDirectory() as d:
        hook = {"session_id": "t", "tool_name": "Bash", "tool_use_id": "x", "tool_input": {"command": cmd}}
        out = subprocess.run([sys.executable, str(Path(e.__file__)), "--run-dir", d, "--proj", d, "--role",
                              "builder", "--phase", "pre"], input=json.dumps(hook), capture_output=True,
                             text=True).stdout
    return json.loads(out or "{}").get("hookSpecificOutput", {})


denied_name = hook_out("taskkill //F //IM python.exe").get("permissionDecision") == "deny"

# A process of this session (a child of this test, itself under the session's claude) may be
# killed by PID; explorer.exe, outside the session, may not.
mine = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
time.sleep(0.5)
own_ok = hook_out(f"kill {mine.pid}").get("permissionDecision") != "deny" and \
    hook_out(f"taskkill /PID {mine.pid} /F").get("permissionDecision") != "deny"
mine.kill()
explorer = [pid for pid, (_, exe) in e._processes().items() if exe == "explorer.exe"]  # noqa: SLF001
foreign_denied = bool(explorer) and \
    hook_out(f"taskkill /PID {explorer[0]} /F").get("permissionDecision") == "deny" and \
    hook_out(f"Stop-Process -Id {explorer[0]}").get("permissionDecision") == "deny"
print("pattern mismatches:", bad, "| by name denied:", denied_name, "| own PID allowed:", own_ok,
      "| foreign PID denied:", foreign_denied)
sys.exit(0 if not bad and denied_name and own_ok and foreign_denied else 1)
