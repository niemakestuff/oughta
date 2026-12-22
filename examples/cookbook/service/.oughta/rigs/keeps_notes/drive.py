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
