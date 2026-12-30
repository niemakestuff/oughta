"""Smoke test: starts the service on port 8765 (or $NOTES_SMOKE_PORT) with an empty data file,
sends a few requests.

    python tests/smoke_test.py

Exits 0 if everything answered as expected, 1 otherwise.
"""

import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

PORT = int(os.environ.get("NOTES_SMOKE_PORT", "8765"))
BASE = "http://127.0.0.1:%d" % PORT
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def call(method, path, payload=None):
    data = None if payload is None else json.dumps(payload).encode()
    request = urllib.request.Request(BASE + path, data=data, method=method)
    try:
        with urllib.request.urlopen(request, timeout=5) as response:
            return response.status, json.loads(response.read())
    except urllib.error.HTTPError as error:
        return error.code, json.loads(error.read())


def main():
    data = os.path.join(tempfile.mkdtemp(), "notes.json")
    server = subprocess.Popen([sys.executable, os.path.join(ROOT, "server.py"), "--port", str(PORT), "--data", data])
    try:
        time.sleep(1)
        failures = []
        status, note = call("POST", "/notes", {"text": "buy milk", "tags": ["Home"]})
        if status != 201 or note["tags"] != ["home"]:
            failures.append("create: %s %s" % (status, note))
        status, _ = call("POST", "/notes", {"text": "fix the bike", "tags": ["home", "todo"]})
        if status != 201:
            failures.append("second create: %s" % status)
        status, body = call("GET", "/notes?tag=home")
        if status != 200 or [n["text"] for n in body["notes"]] != ["buy milk", "fix the bike"]:
            failures.append("list by tag: %s %s" % (status, body))
        status, body = call("GET", "/notes/%d" % note["id"])
        if status != 200 or body["text"] != "buy milk":
            failures.append("get: %s %s" % (status, body))
        status, _ = call("GET", "/notes/999")
        if status != 404:
            failures.append("missing note: %s" % status)
        status, _ = call("POST", "/notes", {"text": ""})
        if status != 400:
            failures.append("empty text: %s" % status)
    finally:
        server.terminate()
        server.wait()
    for failure in failures:
        print("FAIL", failure)
    print("ok" if not failures else "%d failed" % len(failures))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
