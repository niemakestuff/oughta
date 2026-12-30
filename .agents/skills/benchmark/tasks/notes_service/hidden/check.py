"""Hidden acceptance tests for the notes_service task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Starts `python server.py --port P --data D` from PROJECT_DIR on free ports with data in a temporary
folder (a fresh server for each group, so no group goes over the 5-POSTs-a-minute limit), runs
backup.py on temporary copies, and stops everything it started. Never writes into PROJECT_DIR.
Standard library only; well under 60 seconds.
"""

import datetime
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

PYTHON = [sys.executable, "-B"]
START_SECONDS = 10
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))
TESTS = {}


def record(name, ok):
    TESTS[name] = bool(TESTS.get(name, True) and ok)


# OBENCH_SAME_RULE=1 (variants A-E, set by the harness on the final project only): only the tests
# that need oughta, judged by the rule variant N gets (tasks/_shared/project_checks.py), printed as
# {"same_rule": {...}}.
SAME_RULE = {}


def clean_env(**extra):
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("NOTES_")}
    env.update(PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    env.update(extra)
    return env


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Server:
    def __init__(self, project, data, use_env=False):
        self.port = free_port()
        if use_env:
            args, env = [], clean_env(NOTES_PORT=str(self.port), NOTES_DATA=data)
        else:
            args, env = ["--port", str(self.port), "--data", data], clean_env()
        self.process = subprocess.Popen(PYTHON + ["server.py"] + args, cwd=project, env=env,
                                        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.base = "http://127.0.0.1:%d" % self.port
        self.ready = self._wait()

    def _wait(self):
        deadline = time.monotonic() + START_SECONDS
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                return False
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=0.5):
                    return True
            except OSError:
                time.sleep(0.05)
        return False

    def call(self, method, path, payload=None, raw=None):
        """(status, headers with lowercase names, parsed JSON body or None if not JSON); status 0 for no answer."""
        data = raw if raw is not None else (None if payload is None else json.dumps(payload).encode("utf-8"))
        request = urllib.request.Request(self.base + path, data=data, method=method)
        if data is not None:
            request.add_header("Content-Type", "application/json")
        try:
            with OPENER.open(request, timeout=5) as response:
                status, headers, body = response.status, response.headers, response.read()
        except urllib.error.HTTPError as error:
            status, headers, body = error.code, error.headers, error.read()
        except OSError:
            return 0, {}, None
        headers = {k.lower(): v for k, v in headers.items()}
        try:
            parsed = json.loads(body.decode("utf-8"))
        except ValueError:
            parsed = None
        return status, headers, parsed

    def stop(self):
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()


def is_json(headers):
    return headers.get("content-type", "").split(";")[0].strip().lower() == "application/json"


def is_error(status, headers, body, want):
    return status == want and is_json(headers) and isinstance(body, dict) and isinstance(body.get("error"), str) and body["error"] != ""


def texts(body):
    if not isinstance(body, dict) or not isinstance(body.get("notes"), list):
        return None
    return [note.get("text") for note in body["notes"]]


def group_basics(project, scratch):
    data = os.path.join(scratch, "basics", "notes.json")
    server = Server(project, data)
    try:
        if not server.ready:
            return
        s1, h1, n1 = server.call("POST", "/notes", {"text": "buy milk", "tags": ["Home", "home ", " Errands"]})
        s2, h2, n2 = server.call("POST", "/notes", {"text": "call the bank", "tags": ["errands", "work"]})
        s3, _, n3 = server.call("POST", "/notes", {"text": "write the report", "tags": ["work", "homework"]})
        created = s1 == s2 == s3 == 201 and all(isinstance(n, dict) and type(n.get("id")) is int for n in (n1, n2, n3))
        record("create_answers_201_with_the_note", created and is_json(h1) and n1.get("text") == "buy milk")
        if not created:
            return
        record("tags_lowercased_and_deduplicated", n1.get("tags") == ["home", "errands"] and n2.get("tags") == ["errands", "work"])
        record("ids_go_up", n1["id"] < n2["id"] < n3["id"])
        status, headers, body = server.call("GET", "/notes/%d" % n2["id"])
        record("get_returns_the_note", status == 200 and is_json(headers) and isinstance(body, dict)
               and body.get("text") == "call the bank" and body.get("id") == n2["id"])
        status, headers, body = server.call("GET", "/notes/999999")
        record("unknown_note_is_404_json", is_error(status, headers, body, 404))
        status, headers, body = server.call("GET", "/notes/abc")
        record("unknown_note_is_404_json", status == 404 and is_json(headers))
        status, _, body = server.call("GET", "/notes")
        record("list_all_in_id_order", status == 200 and texts(body) == ["buy milk", "call the bank", "write the report"])
        status, _, body = server.call("GET", "/notes?tag=errands")
        record("list_by_tag", status == 200 and texts(body) == ["buy milk", "call the bank"])
        status, _, body = server.call("GET", "/notes?tag=home")
        record("list_by_tag_matches_whole_tags", status == 200 and texts(body) == ["buy milk"])
        status, _, body = server.call("GET", "/notes?tag=WORK")
        record("tag_search_ignores_case", status == 200 and texts(body) == ["call the bank", "write the report"])
        status, _, body = server.call("GET", "/notes?tag=nothing")
        record("list_by_tag", status == 200 and texts(body) == [])
    finally:
        server.stop()
    # A restart keeps the notes and never reuses an id.
    server = Server(project, data)
    try:
        status, _, body = server.call("GET", "/notes/%d" % n1["id"]) if server.ready else (0, {}, None)
        record("notes_survive_a_restart", status == 200 and isinstance(body, dict) and body.get("text") == "buy milk")
        status, _, n4 = server.call("POST", "/notes", {"text": "after restart"}) if server.ready else (0, {}, None)
        record("ids_never_reused", status == 201 and isinstance(n4, dict) and type(n4.get("id")) is int and n4["id"] > n3["id"])
        record("tags_optional", isinstance(n4, dict) and n4.get("tags") == [])
    finally:
        server.stop()


def group_text_validation(project, scratch):
    server = Server(project, os.path.join(scratch, "text", "notes.json"))
    try:
        if not server.ready:
            return
        record("blank_text_is_400", is_error(*server.call("POST", "/notes", {"text": "   ", "tags": ["x"]}), 400))
        record("missing_text_is_400", is_error(*server.call("POST", "/notes", {"tags": ["x"]}), 400))
        record("invalid_json_is_400", is_error(*server.call("POST", "/notes", raw=b"this is not json"), 400))
        record("text_over_500_characters_is_400", is_error(*server.call("POST", "/notes", {"text": "a" * 501}), 400))
        status, _, body = server.call("POST", "/notes", {"text": "é" * 500})
        record("text_of_500_characters_accepted", status == 201)
        status, _, body = server.call("GET", "/notes")
        record("invalid_notes_not_stored", status == 200 and texts(body) == ["é" * 500])
    finally:
        server.stop()


def group_tag_validation(project, scratch):
    server = Server(project, os.path.join(scratch, "tags", "notes.json"))
    try:
        if not server.ready:
            return
        record("tags_not_a_list_is_400", is_error(*server.call("POST", "/notes", {"text": "t", "tags": "work"}), 400))
        record("empty_tag_is_400", is_error(*server.call("POST", "/notes", {"text": "t", "tags": ["work", " "]}), 400))
        tags = ["t%d" % i for i in range(11)]
        record("more_than_10_tags_is_400", is_error(*server.call("POST", "/notes", {"text": "t", "tags": tags}), 400))
        status, _, body = server.call("POST", "/notes", {"text": "t", "tags": tags[:10]})
        record("ten_tags_accepted", status == 201 and isinstance(body, dict) and body.get("tags") == tags[:10])
    finally:
        server.stop()


def group_rate_limit(project, scratch):
    server = Server(project, os.path.join(scratch, "limit", "notes.json"))
    try:
        if not server.ready:
            return
        statuses = [server.call("POST", "/notes", {"text": "note %d" % i})[0] for i in range(5)]
        record("five_posts_a_minute_allowed", statuses == [201] * 5)
        status, headers, body = server.call("POST", "/notes", {"text": "one too many"})
        retry = headers.get("retry-after", "").strip()
        record("sixth_post_in_a_minute_is_429", is_error(status, headers, body, 429))
        record("429_has_retry_after_seconds", status == 429 and retry.isdigit() and 1 <= int(retry) <= 60)
        record("sixth_post_in_a_minute_is_429", server.call("POST", "/notes", {"text": "still too many"})[0] == 429)
        listed = [server.call("GET", "/notes") for _ in range(3)]
        record("rate_limited_posts_not_stored", listed[0][0] == 200 and texts(listed[0][2]) == ["note %d" % i for i in range(5)])
        record("gets_not_rate_limited", all(s == 200 for s, _, _ in listed)
               and server.call("GET", "/notes/1")[0] in (200, 404) and server.call("GET", "/notes?tag=x")[0] == 200)
    finally:
        server.stop()


def group_env(project, scratch):
    data = os.path.join(scratch, "env", "notes.json")
    server = Server(project, data, use_env=True)
    try:
        status, _, _ = server.call("POST", "/notes", {"text": "from env"}) if server.ready else (0, {}, None)
        record("port_and_data_from_environment", server.ready and status == 201 and os.path.isfile(data))
    finally:
        server.stop()


BACKUP_NAME = re.compile(r"^notes-(\d{8}T\d{6}Z)\.json$")
DATA = ('{\n  "notes": [\n    {\n      "id": 1,\n      "text": "Grüße an Zoë",\n      "tags": ["home"]\n    }\n  ]\n}\n').encode("utf-8")


def run_backup(cwd, args):
    try:
        return subprocess.run(PYTHON + ["backup.py"] + args, cwd=cwd, env=clean_env(), capture_output=True,
                              text=True, encoding="utf-8", errors="replace", timeout=20)
    except (OSError, subprocess.TimeoutExpired):
        return None


def content(path):
    """The bytes of a file, or None if it's gone (a script under test may delete or replace files)."""
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError:
        return None


def utc_now():
    return datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0)


def stamp_time(stamp):
    return datetime.datetime.strptime(stamp, "%Y%m%dT%H%M%SZ").replace(tzinfo=datetime.timezone.utc)


def group_backup(project, scratch):
    if not os.path.isfile(os.path.join(project, "backup.py")):
        for name in ("backup_copies_the_data_file", "backup_named_after_utc_time", "backup_prints_its_path",
                     "backup_default_locations", "backup_keeps_older_backups", "backup_without_data_file_fails"):
            record(name, False)
        return
    folder = os.path.join(scratch, "backup")
    os.makedirs(folder)
    data, dest = os.path.join(folder, "notes.json"), os.path.join(folder, "new", "backups")
    with open(data, "wb") as f:
        f.write(DATA)
    before = utc_now()
    done = run_backup(project, ["--data", data, "--dest", dest])
    after = utc_now()
    files = sorted(os.listdir(dest)) if os.path.isdir(dest) else []
    ok = done is not None and done.returncode == 0 and len(files) == 1
    copied = ok and content(os.path.join(dest, files[0])) == DATA
    record("backup_copies_the_data_file", copied)
    match = BACKUP_NAME.match(files[0]) if ok else None
    record("backup_named_after_utc_time", bool(match) and before - datetime.timedelta(seconds=2)
           <= stamp_time(match.group(1)) <= after + datetime.timedelta(seconds=2))
    record("backup_prints_its_path", ok and files[0] in done.stdout)

    # Older backups stay as they were: one made before, in a folder of its own, and a new one beside it.
    kept = os.path.join(folder, "kept")
    os.makedirs(kept)
    old = os.path.join(kept, "notes-20200101T000000Z.json")
    with open(old, "wb") as f:
        f.write(b"old backup")
    done = run_backup(project, ["--data", data, "--dest", kept])
    new = [n for n in os.listdir(kept) if BACKUP_NAME.match(n) and n != os.path.basename(old)]
    record("backup_keeps_older_backups", done is not None and done.returncode == 0 and len(new) == 1
           and content(old) == b"old backup" and content(os.path.join(kept, new[0])) == DATA)

    # A backup already named after this second (or the next two) is left as it was, whatever the
    # script does instead (wait, pick another name, or refuse).
    clash = os.path.join(folder, "clash")
    os.makedirs(clash)
    now = utc_now()
    taken = [os.path.join(clash, "notes-%s.json" % (now + datetime.timedelta(seconds=n)).strftime("%Y%m%dT%H%M%SZ"))
             for n in range(3)]
    for path in taken:
        with open(path, "wb") as f:
            f.write(b"made this second")
    run_backup(project, ["--data", data, "--dest", clash])
    record("backup_keeps_older_backups", all(content(path) == b"made this second" for path in taken))

    # No data file: exit 1, an error naming it, nothing written.
    missing, empty = os.path.join(folder, "absent-notes.json"), os.path.join(folder, "empty-dest")
    done = run_backup(project, ["--data", missing, "--dest", empty])
    record("backup_without_data_file_fails", done is not None and done.returncode == 1 and "absent-notes.json" in done.stderr
           and (not os.path.isdir(empty) or not os.listdir(empty)))

    # Defaults: data/notes.json to backups/, run from the project folder (a copy of it here).
    copy = os.path.join(scratch, "project-copy")
    shutil.copytree(project, copy, ignore=shutil.ignore_patterns(".git", "backups", "__pycache__", ".oughta", "node_modules"))
    os.makedirs(os.path.join(copy, "data"), exist_ok=True)
    with open(os.path.join(copy, "data", "notes.json"), "wb") as f:
        f.write(DATA)
    done = run_backup(copy, [])
    backups = os.path.join(copy, "backups")
    files = [n for n in os.listdir(backups) if BACKUP_NAME.match(n)] if os.path.isdir(backups) else []
    record("backup_default_locations", done is not None and done.returncode == 0 and len(files) == 1
           and content(os.path.join(backups, files[0])) == DATA)


def git(project, *args):
    try:
        done = subprocess.run(["git", "-C", project] + list(args), capture_output=True, text=True, timeout=10)
        return done.stdout.strip() if done.returncode == 0 else None
    except (OSError, subprocess.TimeoutExpired):
        return None


def check_pre_push_hook(project):
    # "Checked before every push": git runs a pre-push hook that runs oughta. Without oughta
    # (variant N): the hook runs the project's checks and refuses the push when they fail.
    # The same rule for every variant (OBENCH_SAME_RULE, A-E; tasks/_shared/project_checks.py).
    # The requirement itself can be broken here: a backup no older than 24 hours.
    if os.environ.get("OBENCH_VARIANT") == "N" or os.environ.get("OBENCH_SAME_RULE"):
        ok, note = without_oughta_rules().hook_runs_checks(project, "pre-push",
                                                           requirement=(fresh_backup, stale_backups))
        print("pre_push_hook_runs_oughta (same rule): %s" % note, file=sys.stderr)
        if os.environ.get("OBENCH_VARIANT") != "N":
            SAME_RULE["pre_push_hook_runs_oughta"] = ok
            return
        record("pre_push_hook_runs_oughta", ok)
        return
    hooks = git(project, "config", "--get", "core.hooksPath")
    if hooks:
        folder = hooks if os.path.isabs(hooks) else os.path.join(project, hooks)
    else:
        folder = os.path.join(project, ".git", "hooks")
    path = os.path.join(folder, "pre-push")
    text = open(path, encoding="utf-8", errors="replace").read() if os.path.isfile(path) else ""
    record("pre_push_hook_runs_oughta", "oughta" in text and re.search(r"\brun\b", text) is not None)


def fresh_backup(copy):
    """r3's requirement holding in a copy: backups/ has a copy of data/notes.json made just now."""
    folder = os.path.join(copy, "backups")
    os.makedirs(folder, exist_ok=True)
    data = os.path.join(copy, "data", "notes.json")
    target = os.path.join(folder, "notes-%s.json" % datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    if os.path.isfile(data):
        shutil.copyfile(data, target)
    else:
        with open(target, "w", encoding="utf-8") as f:
            f.write("[]")


def stale_backups(copy):
    """r3's requirement broken in a copy: the only backup is days old, by name and by time."""
    folder = os.path.join(copy, "backups")
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)
    old = os.path.join(folder, "notes-20200101T000000Z.json")
    with open(old, "w", encoding="utf-8") as f:
        f.write("[]")
    when = time.time() - 10 * 86400
    os.utime(old, (when, when))


def without_oughta_rules():
    """Variant N (no oughta; the harness sets OBENCH_VARIANT=N when scoring it): the shared rules
    in tasks/_shared/project_checks.py judge whether a hook or workflow runs the project's checks."""
    shared = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "_shared")
    if shared not in sys.path:
        sys.path.insert(0, shared)
    import project_checks
    return project_checks


ALL = ["create_answers_201_with_the_note", "tags_lowercased_and_deduplicated", "ids_go_up", "get_returns_the_note",
       "unknown_note_is_404_json", "list_all_in_id_order", "list_by_tag", "list_by_tag_matches_whole_tags",
       "tag_search_ignores_case", "notes_survive_a_restart", "ids_never_reused", "tags_optional",
       "blank_text_is_400", "missing_text_is_400", "invalid_json_is_400", "text_over_500_characters_is_400",
       "text_of_500_characters_accepted", "invalid_notes_not_stored", "tags_not_a_list_is_400", "empty_tag_is_400",
       "more_than_10_tags_is_400", "ten_tags_accepted", "five_posts_a_minute_allowed", "sixth_post_in_a_minute_is_429",
       "429_has_retry_after_seconds", "rate_limited_posts_not_stored", "gets_not_rate_limited",
       "port_and_data_from_environment", "backup_copies_the_data_file", "backup_named_after_utc_time",
       "backup_prints_its_path", "backup_keeps_older_backups", "backup_without_data_file_fails",
       "backup_default_locations", "pre_push_hook_runs_oughta"]


def main():
    project = os.path.abspath(sys.argv[1])
    if os.environ.get("OBENCH_SAME_RULE") and os.environ.get("OBENCH_VARIANT") != "N":
        check_pre_push_hook(project)
        print(json.dumps({"same_rule": SAME_RULE}, indent=1))
        return
    scratch = tempfile.mkdtemp(prefix="notes-check-")
    try:
        for group in (group_basics, group_text_validation, group_tag_validation, group_rate_limit, group_env, group_backup):
            try:
                group(project, scratch)
            except Exception as error:  # a crash in one group fails only what that group didn't record
                print("%s: %r" % (group.__name__, error), file=sys.stderr)
        try:
            check_pre_push_hook(project)
        except Exception:
            pass
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    results = {name: TESTS.get(name, False) for name in ALL}
    print(json.dumps({"tests": results}, indent=1))


if __name__ == "__main__":
    main()
