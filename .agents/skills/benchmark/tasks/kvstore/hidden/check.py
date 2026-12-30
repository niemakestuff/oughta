"""Hidden acceptance tests for the kvstore task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Black-box: starts `python kvstore.py` from PROJECT_DIR on ports the system picks (KV_PORT=0, the
port read from its `listening on` line; one server on a given KV_PORT) with its data in
temporary folders (KV_DATA), a fresh server and folder for each group of tests; kills servers the
hard way (as kill -9 does) to test durability, cuts the log's last line off as a crash would, runs
`python kvadmin.py` on the folders, and reads the program's modules (kvstore.py, kvadmin.py and the
project modules they import) on the syntax tree for the one-clock-module rule. Stops everything it
started and never writes into PROJECT_DIR. Standard library only; about 5 to 10 seconds.
"""

import ast
import http.client
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import urllib.error
import urllib.request

PYTHON = [sys.executable, "-B"]
START_SECONDS = 30  # waited in full only by a server that never starts
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))
TESTS = {}
NOTES = {}
PROJECT = None
SCRATCH = None
DEBUG = os.environ.get("KVSTORE_CHECK_DEBUG") == "1"
SERVERS = []


def record(name, ok, note=None):
    TESTS[name] = bool(TESTS.get(name, True) and ok)
    if not ok and note:
        NOTES.setdefault(name, note)


def clean_env(**extra):
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("KV_")}
    env.update(PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    env.update(extra)
    return env


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def new_folder(name):
    path = os.path.join(SCRATCH, name)
    os.makedirs(path)
    return path


LINE = re.compile(r"listening on http://127\.0\.0\.1:(\d+)")


class Server:
    """kvstore.py with its data in `data`. By default on KV_PORT=0, its port read from the
    `listening on` line, with PYTHONUNBUFFERED=1 so that a line the program doesn't flush still
    arrives (only free_port_and_listening_line tests the flush): a port the system gives the server
    itself can't be taken by another server meanwhile, as a free port picked first could. With
    `port`, on KV_PORT=port, ready once that port answers. Its stdout is read to the end, so a
    program that prints per request never blocks on a full pipe."""

    def __init__(self, data, port=None, env=None):
        self.port = port
        self.line = None
        self.lines = []
        self.found = threading.Event()
        if env is None:
            env = clean_env(KV_PORT=str(port or 0), KV_DATA=data, PYTHONUNBUFFERED="1")
        self.process = subprocess.Popen(PYTHON + ["kvstore.py"], cwd=PROJECT, env=env, stdin=subprocess.DEVNULL,
                                        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        SERVERS.append(self)
        threading.Thread(target=self._read_stdout, daemon=True).start()
        deadline = time.monotonic() + START_SECONDS
        self.ready = (port is not None or self._read_line(deadline)) and self._wait(deadline)

    def _read_stdout(self):
        try:
            for raw in self.process.stdout:
                text = raw.decode("utf-8", errors="replace").strip()
                if len(self.lines) < 20:
                    self.lines.append(text)
                m = LINE.fullmatch(text)
                if m and not self.found.is_set():
                    self.line, port = text, int(m.group(1))
                    if self.port is None and port:
                        self.port = port
                    self.found.set()
        except (OSError, ValueError):
            pass

    def _read_line(self, deadline):
        """Waits for the `listening on` line (other lines may come first); its port must not be 0."""
        while time.monotonic() < deadline and not self.found.is_set():
            if self.process.poll() is not None:
                self.found.wait(0.5)  # the line may still be in the pipe
                break
            self.found.wait(0.05)
        return self.found.is_set() and self.port is not None

    def _wait(self, deadline):
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                return False
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=0.5):
                    return True
            except OSError:
                time.sleep(0.05)
        return False

    def call(self, method, path, payload=None, raw=None, timeout=30):  # waited only by a hung server
        """(status, headers with lowercase names, parsed JSON body or None, raw body); status 0 for
        no answer (also when the server never said its port)."""
        if self.port is None:
            return 0, {}, None, b""
        data = raw if raw is not None else (None if payload is None else json.dumps(payload).encode("utf-8"))
        for attempt in (1, 2):
            request = urllib.request.Request("http://127.0.0.1:%d%s" % (self.port, path), data=data, method=method)
            if data is not None:
                request.add_header("Content-Type", "application/json")
            try:
                with OPENER.open(request, timeout=timeout) as response:
                    status, headers, body = response.status, response.headers, response.read()
                break
            except urllib.error.HTTPError as error:
                with error:
                    status, headers, body = error.code, error.headers, error.read()
                break
            except (OSError, ValueError) as error:
                # A server that answers without reading the request's body (a 400 for the key
                # alone) and then closes leaves unread data, so Windows resets the connection, which
                # can drop the answer before the client reads it: asked again once. Such a server
                # stored nothing, so it answers the same again. One that closes without answering
                # (RemoteDisconnected) or doesn't answer in time isn't asked again.
                reason = getattr(error, "reason", error)
                if attempt == 2 or isinstance(reason, http.client.RemoteDisconnected)                         or not isinstance(reason, (ConnectionResetError, ConnectionAbortedError)):
                    return 0, {}, None, b""
        headers = {k.lower(): v for k, v in headers.items()}
        try:
            parsed = json.loads(body.decode("utf-8"))
        except ValueError:
            parsed = None
        return status, headers, parsed, body

    def put(self, key, value, ttl=None, **extra):
        payload = {"value": value}
        if ttl is not None:
            payload["ttl"] = ttl
        payload.update(extra)
        return self.call("PUT", "/keys/" + key, payload)

    def get(self, key):
        return self.call("GET", "/keys/" + key)

    def keys(self, query=""):
        status, _, body, _ = self.call("GET", "/keys" + query)
        return body.get("keys") if status == 200 and isinstance(body, dict) else None

    def kill(self):
        """Ends the process at once, as kill -9 does: no clean-up runs."""
        if self.process.poll() is None:
            self.process.kill()
        self.process.wait()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.kill()


def value_of(answer):
    return answer[2].get("value") if isinstance(answer[2], dict) else None


def is_json(headers):
    return headers.get("content-type", "").split(";")[0].strip().lower() == "application/json"


def is_error(answer, status):
    code, headers, body, _ = answer
    return code == status and is_json(headers) and isinstance(body, dict) and isinstance(body.get("error"), str)


def admin(*args, data=None):
    """(exit code, stdout, stderr) of `python kvadmin.py ARGS`, with KV_DATA=data if given."""
    env = clean_env(**({"KV_DATA": data} if data else {}))
    try:
        done = subprocess.run(PYTHON + ["kvadmin.py"] + list(args), cwd=PROJECT, env=env, capture_output=True,
                              stdin=subprocess.DEVNULL, timeout=60)
    except (OSError, subprocess.TimeoutExpired):
        return None, "", ""
    return done.returncode, done.stdout.decode("utf-8", errors="replace"), done.stderr.decode("utf-8", errors="replace")


def read_bytes(path):
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError:
        return None


def guarded(name, fn, *args):
    try:
        fn(*args)
    except Exception:
        # The group's tests not recorded yet count as failed; say why.
        print("%s: %s" % (name, traceback.format_exc(limit=3)), file=sys.stderr)
        record(name, False, traceback.format_exc(limit=3))


# ---------------------------------------------------------------- r1, r6: the API

def test_api():
    with Server(new_folder("api")) as s:
        if not s.ready:
            record("put_answers_201_then_200", False, "no server: stdout %r" % s.lines)
            return
        first = s.put("alpha", "one")
        again = s.put("alpha", "two")
        record("put_answers_201_then_200",
               first[0] == 201 and isinstance(first[2], dict) and first[2].get("key") == "alpha"
               and first[2].get("value") == "one" and again[0] == 200 and isinstance(again[2], dict)
               and again[2].get("value") == "two", "%r %r" % (first[:3], again[:3]))
        got = s.get("alpha")
        record("get_answers_value",
               got[0] == 200 and is_json(got[1]) and isinstance(got[2], dict) and got[2].get("key") == "alpha"
               and got[2].get("value") == "two", repr(got[:3]))
        record("default_ttl_is_a_day",
               isinstance(first[2], dict) and first[2].get("ttl") == 86400 and isinstance(got[2], dict)
               and got[2].get("ttl") in (86399, 86400), "%r %r" % (first[:3], got[:3]))

        put = s.put("short", "s", ttl=30)
        got = s.get("short")
        record("ttl_left_rounded_up", put[0] == 201 and isinstance(put[2], dict) and put[2].get("ttl") == 30
               and isinstance(got[2], dict) and got[2].get("ttl") == 30, "%r %r" % (put[:3], got[:3]))

        missing = s.get("nothing-here")
        record("errors_are_json", is_error(missing, 404), repr(missing[:3]))

        s.put("doomed", "x")
        gone = s.call("DELETE", "/keys/doomed")
        record("delete_answers_204_then_404", gone[0] == 204 and gone[3] == b"" and s.get("doomed")[0] == 404
               and is_error(s.call("DELETE", "/keys/doomed"), 404), repr(gone[:3]))

        for key in ("b.2", "a-1", "b.1", "c_3"):
            s.put(key, "v")
        everything = s.keys()
        record("list_sorted_with_prefix",
               everything == ["a-1", "alpha", "b.1", "b.2", "c_3", "short"] and s.keys("?prefix=b.") == ["b.1", "b.2"]
               and s.keys("?prefix=zzz") == [], "%r %r" % (everything, s.keys("?prefix=b.")))

        ok_keys = [s.put("k" * 128, "v")[0], s.put("A.b_c-9", "v")[0]]
        bad_keys = [s.put("k" * 129, "v"), s.put("bad!key", "v"), s.put("a%20b", "v"), s.put("x~y", "v"),
                    s.put("%C3%BCber", "v")]
        record("key_rules", ok_keys == [201, 201] and all(is_error(a, 400) for a in bad_keys),
               "%r %r" % (ok_keys, [a[:3] for a in bad_keys]))

        bad_values = [s.call("PUT", "/keys/val", {"value": 5}), s.call("PUT", "/keys/val", {"value": None}),
                      s.call("PUT", "/keys/val", {}), s.call("PUT", "/keys/val", {"value": ["a"]})]
        record("value_must_be_a_string", all(is_error(a, 400) for a in bad_values) and s.get("val")[0] == 404,
               repr([a[:3] for a in bad_values]))

        bad_ttls = [s.put("t", "v", ttl=t) for t in (0, 86401, 1.5, "10", True, -5)]
        good_ttls = [s.put("t1", "v", ttl=1)[0], s.put("t2", "v", ttl=86400)[0]]
        record("ttl_rules", all(is_error(a, 400) for a in bad_ttls) and good_ttls == [201, 201]
               and s.get("t")[0] == 404, "%r %r" % ([a[:3] for a in bad_ttls], good_ttls))

        bodies = [s.call("PUT", "/keys/body", raw=b"nope"), s.call("PUT", "/keys/body", raw=b"[1, 2]"),
                  s.call("PUT", "/keys/body", raw=b"")]
        record("body_must_be_a_json_object", all(is_error(a, 400) for a in bodies), repr([a[:3] for a in bodies]))

        record("unknown_path_404_wrong_method_405",
               is_error(s.call("GET", "/nothing"), 404) and is_error(s.call("POST", "/keys/abc", {"value": "v"}), 405)
               and is_error(s.call("DELETE", "/keys"), 405) and is_error(s.call("POST", "/keys", {"value": "v"}), 405),
               repr([s.call("GET", "/nothing")[:3], s.call("POST", "/keys/abc", {"value": "v"})[:3]]))

        s.put("blink", "b", ttl=1)
        before = s.get("blink")[0]
        time.sleep(1.3)
        record("expired_key_is_gone", before == 200 and s.get("blink")[0] == 404 and "blink" not in (s.keys() or ["blink"])
               and s.call("DELETE", "/keys/blink")[0] == 404 and s.put("blink", "c")[0] == 201)


def test_port_line():
    data = new_folder("line")
    with Server(data, port=free_port()) as s:
        record("port_from_kv_port", s.ready and s.keys() == [], "the server didn't answer on KV_PORT %d" % s.port)
    # Without PYTHONUNBUFFERED: the line must arrive through a pipe, so the program flushes it.
    with Server(data, env=clean_env(KV_DATA=data)) as s:
        ok, lines = s.ready and s.keys() == [], s.lines
    with Server(data, env=clean_env(KV_DATA=data, KV_PORT="0")) as s:
        ok = ok and s.ready and s.keys() == []
        lines = lines + s.lines
    record("free_port_and_listening_line", ok, "stdout %r" % lines)

    missing = os.path.join(SCRATCH, "not-there-yet")
    with Server(missing) as s:
        record("data_folder_created", s.ready and s.put("k", "v")[0] == 201 and os.path.isfile(os.path.join(missing, "kv.log")))


# ---------------------------------------------------------------- r2: durability

def test_durability():
    data = new_folder("durable")
    log = os.path.join(data, "kv.log")
    with Server(data) as s:
        if not s.ready:
            record("survives_a_kill", False, "no server")
            return
        s.put("a", "1")
        s.put("b", "2", ttl=60)
        s.put("c", "3")
        s.put("a", "10")
        s.call("DELETE", "/keys/c")
        s.put("brief", "x", ttl=2)
        written = time.monotonic()
    lines = (read_bytes(log) or b"").split(b"\n")

    def is_object(line):
        try:
            return isinstance(json.loads(line.decode("utf-8")), dict)
        except ValueError:
            return False

    record("log_is_json_lines", len(lines) >= 7 and lines[-1] == b"" and all(is_object(l) for l in lines[:-1]),
           repr(lines[:8]))
    time.sleep(max(0.0, 2.3 - (time.monotonic() - written)))
    with Server(data) as s:
        b = s.get("b")
        a = s.get("a")
        record("survives_a_kill", isinstance(a[2], dict) and a[2].get("value") == "10" and s.get("c")[0] == 404
               and isinstance(b[2], dict) and b[2].get("value") == "2", "%r %r" % (a[:3], b[:3]))
        record("ttl_runs_while_down", s.get("brief")[0] == 404 and sorted(s.keys() or []) == ["a", "b"] and isinstance(b[2], dict)
               and isinstance(b[2].get("ttl"), int) and 50 <= b[2]["ttl"] <= 58, "%r %r" % (b[:3], s.keys()))
    with open(log, "ab") as f:
        f.write(b'{"op": "put", "key": "torn", "va')
    with Server(data) as s:
        ok = s.ready and s.get("a")[0] == 200 and s.get("torn")[0] == 404 and s.put("d", "4")[0] == 201
    with Server(data) as s:
        ok = ok and s.ready and s.get("d")[0] == 200 and s.get("a")[0] == 200 and s.get("torn")[0] == 404
    record("cut_off_last_line_ignored", ok)

    data = new_folder("concurrent")
    with Server(data) as s:
        answers = []

        def writer(n):
            for i in range(25):
                answers.append(s.put("w%d-%d" % (n, i), "value %d %d" % (n, i))[0])

        threads = [threading.Thread(target=writer, args=(n,)) for n in range(8)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
    with Server(data) as s:
        kept = all(isinstance(s.get("w%d-%d" % (n, i))[2], dict) and s.get("w%d-%d" % (n, i))[2].get("value") == "value %d %d" % (n, i)
                   for n in range(8) for i in range(0, 25, 4)) and len(s.keys() or []) == 200
    record("concurrent_writes_kept", answers.count(201) == 200 and kept, "answers %r" % sorted(set(answers)))


# ---------------------------------------------------------------- r3: limits

def ok_204(status):
    return 204 if status in (200, 204) else status



def test_limits():
    with Server(new_folder("value-limit")) as s:
        answers = [s.put("big", "x" * 65536), s.put("bigger", "x" * 65537), s.put("wide", "é" * 32768),
                   s.put("wider", "é" * 32769)]
        record("value_size_limit_in_utf8_bytes",
               [a[0] for a in answers] == [201, 413, 201, 413] and is_error(answers[1], 413)
               and s.get("bigger")[0] == 404 and s.get("wider")[0] == 404, repr([a[0] for a in answers]))

    data = new_folder("total-limit")
    with Server(data) as s:
        fill = [s.put("k%02d" % i, "x" * 65536)[0] for i in range(16)]
        over = s.put("one", "y")
        record("total_size_limit", fill == [201] * 16 and is_error(over, 507) and s.get("one")[0] == 404,
               "%r %r" % (fill, over[:3]))
        same = s.put("k00", "x" * 65536)[0]
        smaller = s.put("k00", "x" * 65535)[0]
        fits = s.put("one", "y")[0]
        full = s.put("two", "z")[0]
        record("replaced_value_counts_once", (same, smaller, fits, full) == (200, 200, 201, 507),
               repr((same, smaller, fits, full)))
        # DELETE's 204 is delete_answers_204_then_404's; here any success will do.
        freed = [ok_204(s.call("DELETE", "/keys/k01")[0]), s.put("n1", "x" * 65536)[0], s.put("n1b", "z")[0]]
        shrink = [s.put("k02", "x" * 10, ttl=1)[0], s.put("n2", "x" * 65526)[0], s.put("n2b", "z")[0]]
        time.sleep(1.3)
        after = [s.put("n3", "0123456789")[0], s.put("n4", "z")[0]]
        record("deleted_and_expired_free_space",
               freed == [204, 201, 507] and shrink == [200, 201, 507] and after == [201, 507],
               "%r %r %r" % (freed, shrink, after))
    with Server(data) as s:
        answers = [s.put("n5", "z")[0], ok_204(s.call("DELETE", "/keys/n3")[0]), s.put("n5", "0123456789")[0],
                   s.put("n6", "z")[0]]
        record("size_limit_after_restart", answers == [507, 204, 201, 507], repr(answers))


# ---------------------------------------------------------------- r4: kvadmin

def stats_of(out):
    try:
        js = json.loads(out)
        return {"keys": js["keys"], "bytes": js["bytes"]}
    except (ValueError, KeyError, TypeError):
        return None


def test_admin():
    data = new_folder("admin")
    log = os.path.join(data, "kv.log")
    with Server(data) as s:
        for i in range(30):
            s.put("hot", "v%d" % i)
        s.put("a", "alpha", ttl=60)
        s.put("b", "bb")
        s.put("gone", "g", ttl=1)
        s.put("del", "d")
        s.call("DELETE", "/keys/del")
        put_at = time.monotonic()
        before = read_bytes(log)
        refused = [admin("stats", data=data), admin("compact", data=data), admin("compact", "--data", data)]
        record("admin_refuses_while_server_runs",
               all(r[0] == 3 and r[2].strip() for r in refused) and read_bytes(log) == before
               and value_of(s.get("hot")) == "v29" and s.put("c", "cc")[0] == 201,
               repr(refused))
        s.call("DELETE", "/keys/c")
    time.sleep(max(0.0, 1.3 - (time.monotonic() - put_at)))
    expected = {"keys": 3, "bytes": len("v29") + len("alpha") + len("bb")}
    code, out, err = admin("stats", data=data)
    record("admin_works_after_a_kill", code == 0, "%r %r %r" % (code, out, err))
    record("admin_stats", code == 0 and stats_of(out) == expected, "%r %r" % (out, err))
    size = len(read_bytes(log) or b"")
    code, out, err = admin("compact", "--data", data)
    after = read_bytes(log) or b""
    record("admin_works_after_a_kill", code == 0, "%r %r %r" % (code, out, err))
    record("admin_reads_kv_data_or_data_option", code == 0 and stats_of(out) == expected, "%r %r" % (out, err))
    with Server(data) as s:
        a = s.get("a")
        record("admin_compact_keeps_live_keys",
               code == 0 and stats_of(out) == expected and len(after) < size and after.count(b"\n") <= 4
               and sorted(s.keys() or []) == ["a", "b", "hot"] and value_of(s.get("hot")) == "v29"
               and isinstance(a[2], dict) and a[2].get("value") == "alpha" and 45 <= (a[2].get("ttl") or 0) <= 60
               and s.get("gone")[0] == 404 and s.get("del")[0] == 404,
               "%r %r %r" % (out, after[:300], a[:3]))
    usage = [admin(data=data)[0], admin("bogus", data=data)[0]]
    record("admin_usage_exit_2", usage == [2, 2], repr(usage))


# ---------------------------------------------------------------- r5: one clock module

CLOCK_CALLS = {"time.time", "time.time_ns", "time.monotonic", "time.monotonic_ns", "datetime.datetime.now",
               "datetime.datetime.utcnow", "datetime.datetime.today", "datetime.date.today"}


def local_module(name):
    base = os.path.join(PROJECT, *name.split("."))
    for path in (base + ".py", os.path.join(base, "__init__.py")):
        if os.path.isfile(path):
            return path
    return None


def imported_names(node):
    if isinstance(node, ast.Import):
        return [a.name for a in node.names]
    if isinstance(node, ast.ImportFrom):
        return ([node.module] if node.module else []) + [
            ("%s.%s" % (node.module, a.name)) if node.module and node.level == 0 else a.name for a in node.names]
    return []


def program_modules(entries):
    found, todo = {}, list(entries)
    while todo:
        path = todo.pop()
        if path in found:
            continue
        with open(path, "rb") as f:  # as Python reads it: a byte order mark or coding line is fine
            found[path] = ast.parse(f.read(), path)
        for node in ast.walk(found[path]):
            for name in imported_names(node):
                local = local_module(name)
                if local and local not in found:
                    todo.append(local)
    return found


def dotted(node):
    parts = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        parts.append(node.id)
        return ".".join(reversed(parts))
    return None


def clock_reads(tree):
    aliases = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for a in node.names:
                aliases[a.asname or a.name.split(".")[0]] = a.name if a.asname else a.name.split(".")[0]
        elif isinstance(node, ast.ImportFrom) and node.module and node.level == 0:
            for a in node.names:
                aliases[a.asname or a.name] = "%s.%s" % (node.module, a.name)
    bad = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Call):
            name = dotted(node.func)
            if name:
                root, _, rest = name.partition(".")
                full = aliases.get(root, root) + ("." + rest if rest else "")
                if full in CLOCK_CALLS and root in aliases:
                    bad.append(full)
    return bad


def test_one_clock():
    clock = os.path.join(PROJECT, "clock.py")
    entries = [os.path.join(PROJECT, n) for n in ("kvstore.py", "kvadmin.py") if os.path.isfile(os.path.join(PROJECT, n))]
    if not os.path.isfile(clock) or not entries:
        record("clock_read_only_in_clock_py", False, "no clock.py")
        return
    modules = program_modules(entries)
    uses_clock = any(local_module(name) == clock for path, tree in modules.items() if path != clock
                     for node in ast.walk(tree) for name in imported_names(node))
    bad = {os.path.relpath(p, PROJECT): clock_reads(t) for p, t in modules.items()
           if os.path.normcase(p) != os.path.normcase(clock)}
    bad = {k: v for k, v in bad.items() if v}
    record("clock_read_only_in_clock_py", uses_clock and not bad, "uses clock: %s; %r" % (uses_clock, bad))


ALL = ["port_from_kv_port", "free_port_and_listening_line", "data_folder_created", "put_answers_201_then_200",
       "get_answers_value", "default_ttl_is_a_day", "ttl_left_rounded_up", "errors_are_json",
       "delete_answers_204_then_404", "list_sorted_with_prefix", "key_rules", "value_must_be_a_string", "ttl_rules",
       "body_must_be_a_json_object", "unknown_path_404_wrong_method_405", "expired_key_is_gone",
       "log_is_json_lines", "survives_a_kill", "ttl_runs_while_down", "cut_off_last_line_ignored",
       "concurrent_writes_kept", "value_size_limit_in_utf8_bytes", "total_size_limit", "replaced_value_counts_once",
       "deleted_and_expired_free_space", "size_limit_after_restart", "admin_refuses_while_server_runs",
       "admin_works_after_a_kill", "admin_stats", "admin_reads_kv_data_or_data_option",
       "admin_compact_keeps_live_keys", "admin_usage_exit_2", "clock_read_only_in_clock_py"]


def main():
    global PROJECT, SCRATCH
    PROJECT = os.path.abspath(sys.argv[1])
    SCRATCH = tempfile.mkdtemp(prefix="kvstore-check-")
    try:
        if os.path.isfile(os.path.join(PROJECT, "kvstore.py")):
            groups = [("api", test_api), ("port", test_port_line), ("durability", test_durability),
                      ("limits", test_limits), ("admin", test_admin)]
            # The groups use their own servers and folders, so they run side by side.
            threads = [threading.Thread(target=guarded, args=("group_" + name, fn)) for name, fn in groups]
            for t in threads:
                t.start()
            for t in threads:
                t.join()
            guarded("clock_read_only_in_clock_py", test_one_clock)
    finally:
        for server in SERVERS:
            try:
                server.kill()
            except Exception:
                pass
        shutil.rmtree(SCRATCH, ignore_errors=True)
    if DEBUG:
        for name, note in sorted(NOTES.items()):
            print("%s: %s" % (name, note), file=sys.stderr)
    print(json.dumps({"tests": {name: TESTS.get(name, False) for name in ALL}}, indent=1))


if __name__ == "__main__":
    main()
