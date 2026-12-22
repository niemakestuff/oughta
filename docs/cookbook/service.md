# Cookbook: an ought over a service

A service that keeps running, such as an HTTP server, can't be checked by one command that runs and exits. A driver script in the rig folder starts it, waits until it's listening, sends it requests, stops it, and prints what it saw as JSON; the rig runs the driver and a Starlark `judge` decides the verdict. A service that can't start is `UNKNOWN`; one that answers wrong is `FAIL`.

Runnable project: `examples/cookbook/service/`. The service is `notes/server.py`, a small notes server in Python: `--port 0` makes it listen on a free port, `--data` names the folder it keeps notes in, and it prints `listening on http://127.0.0.1:PORT` once it accepts requests.

```text
cd examples/cookbook/service
oughta drill
oughta run -v
```

## The spec

```yaml
# oughts/notes.yaml
intent: The notes service keeps the notes it's given.

keeps_notes:
  intent: >
    The notes service answers a note POSTed to /notes with 201 and the note's id; GET /notes/ID then
    answers 200 with the note's text, and GET /notes/ID for an id it never gave answers 404.
  checked: always
```

## The driver

```py
# .oughta/rigs/keeps_notes/drive.py
# keeps_notes: starts the notes service on a free port with its data in a new temporary folder,
# waits until it says where it's listening, sends the requests, stops it (also when something
# fails), and prints what it saw as JSON: [status, body] for each request, status 0 for no answer.
# It only drives the service; the rig decides the verdict.
import json
import queue
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

SERVICE = [sys.executable, "-B", "notes/server.py", "--port", "0"]
START_SECONDS = 10
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))  # localhost: no proxy


def request(base, method, path, body=None):
    try:
        with OPENER.open(urllib.request.Request(base + path, body, method=method), timeout=5) as r:
            return [r.status, r.read().decode()]
    except urllib.error.HTTPError as e:
        return [e.code, e.read().decode()]
    except OSError as e:
        return [0, str(e)]


def read_lines(service, lines):
    for line in service.stdout:
        lines.put(line)
    lines.put(None)


def drive(service, note):
    lines = queue.Queue()  # read on a thread: a pipe can't be read with a timeout on every system
    threading.Thread(target=read_lines, args=(service, lines), daemon=True).start()
    deadline, output = time.monotonic() + START_SECONDS, ""
    while True:
        try:
            line = lines.get(timeout=max(0, deadline - time.monotonic()))
        except queue.Empty:
            return {"started": False, "error": "it didn't listen within %d seconds" % START_SECONDS}
        if line is None:
            return {"started": False, "error": "it exited with code %d before listening: %s" % (service.wait(), output.strip()[-500:])}
        if line.startswith("listening on "):
            base = line.split()[-1]
            break
        output += line
    created = request(base, "POST", "/notes", note.encode())
    return {
        "started": True,
        "created": created,
        "read": request(base, "GET", "/notes/" + urllib.parse.quote(created[1])),
        "never_given": request(base, "GET", "/notes/999999"),
    }


def main():
    with tempfile.TemporaryDirectory() as data:
        service = subprocess.Popen(SERVICE + ["--data", data], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                   text=True, encoding="utf-8", errors="replace")
        try:
            seen = drive(service, sys.argv[1])
        finally:
            service.kill()
            service.wait()
    print(json.dumps(seen))


main()
```

## The rig

```python
# .oughta/rigs/keeps_notes/rig.star
# keeps_notes: runs drive.py, next to this file, which starts the notes service, sends it the
# requests and prints what it saw as JSON. The driver is inside the hashing boundary, so editing it
# is drift. PYTHON names the interpreter: python3 unless set.

DRIVER = ".oughta/rigs/keeps_notes/drive.py"
NOTE = "buy milk"

Run = record(exit_code = int, stdout = str, stderr = str)

# The decision logic, shared by the probe and the drill probe.
def judge(run: Run) -> Verdict:
    text = run.stdout.strip()
    if run.exit_code != 0 or not text.startswith("{"):
        return Verdict.Unknown("the driver failed (exit code %d): %s" % (run.exit_code, (run.stderr + text).strip()[-300:]))
    seen = json.decode(text)
    if not seen["started"]:
        return Verdict.Unknown("the service didn't start: " + seen["error"])
    status, note_id = seen["created"]
    if status != 201:
        return Verdict.Fail("POST /notes answered %d %r, expected 201 and the note's id" % (status, note_id))
    status, body = seen["read"]
    if status != 200 or body != NOTE:
        return Verdict.Fail("GET /notes/%s answered %d %r, expected 200 %r" % (note_id, status, body, NOTE))
    status, body = seen["never_given"]
    if status != 404:
        return Verdict.Fail("GET /notes/999999, an id never given, answered %d %r, expected 404" % (status, body))
    return Verdict.Pass

def probe(ctx: ProbeContext, PYTHON: str = "python3") -> Verdict:
    result = ctx.run_command([PYTHON, "-B", DRIVER, NOTE], timeout_in_ms = 30000)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)    # no interpreter, or the driver timed out
    out = result.value
    return judge(Run(exit_code = out.exit_code, stdout = out.standard_output, stderr = out.standard_error))

def drill_case(param: Run) -> Verdict:
    return judge(param)

# What the driver prints, built by hand.
def seen(created: list, read: list, never_given: list) -> Run:
    return Run(exit_code = 0, stderr = "", stdout = json.encode(
        {"started": True, "created": created, "read": read, "never_given": never_given}))

def not_started(error: str) -> Run:
    return Run(exit_code = 0, stderr = "", stdout = json.encode({"started": False, "error": error}))

NOT_FOUND = [404, "not found"]

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 60000)
        .drill_probe(drill_case, cases = [
            (seen([201, "1"], [200, NOTE], NOT_FOUND), Verdict.Pass),
            (seen([500, "error"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], [200, "buy mil"], NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], [200, NOTE], [200, ""]), Verdict.Fail),
            (seen([0, "[WinError 10054] connection reset"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (not_started("it exited with code 1 before listening: OSError: [Errno 98] Address in use"), Verdict.Unknown),
            (not_started("it didn't listen within 10 seconds"), Verdict.Unknown),
            (Run(exit_code = 1, stdout = "", stderr = "Traceback (most recent call last): ..."), Verdict.Unknown),
        ])
    )
```

The drill cases are what the driver prints, built by hand, so `oughta drill` checks `judge` without starting anything.

## Notes

- Port 0 lets the system pick a free port, so parallel runs and a copy already running on the usual port don't collide. The driver reads the port from the line the service prints when it starts listening, instead of guessing it or polling.
- The service keeps its data in a new temporary folder, never in the project, and the folder is removed when the driver ends.
- The driver stops the service in a `finally`, also when a request fails or the service doesn't start in time. If the driver itself runs out of time, `oughta` kills it and every process it started: the probe never hangs and never leaves the service running.
- The driver is in the rig folder, inside the hashing boundary, so editing it is drift. When several oughts drive the same service, put the driver in `.oughta/shared/` and have each rig pass the requests it needs.
- `PYTHON` names the interpreter, `python3` unless set; on Windows it's often `python`. Pin it as `oughta help cookbook/pinning` says. A service in another language works the same way: the driver starts its command instead.
- For a service that's already running elsewhere, ask it directly instead: `oughta help cookbook/sensor`.
