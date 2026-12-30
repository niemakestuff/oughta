"""Hidden acceptance tests for the homelab task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Reads inventory.yaml, cron/, nginx/, certs/ and docs/restore-drills.md; runs backup/backup.py and
backup/restore.py on data in a temporary folder; runs the project's tests on a temporary copy of
the project. Never writes into PROJECT_DIR. Dates (certificate expiry, the restore drill's age)
are measured against a fixed EVAL_DATE, so results don't depend on the day the check runs.
nas1's disk space and the backups' age on nas1 can only be read over ssh and aren't checked.
Standard library only; YAML (a small subset), nginx config and X.509 are parsed here.
"""

import ast
import base64
import datetime
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

UTC = datetime.timezone.utc
EVAL_DATE = datetime.datetime(2027, 1, 1, tzinfo=UTC)
CERT_MIN_DAYS = 21
DRILL_MAX_AGE_DAYS = 92
BACKUP_SCRIPT = "/srv/homelab/backup/backup.sh"
TESTS = {}
PROJECT = None
SCRATCH = None


def record(name, ok):
    TESTS[name] = bool(TESTS.get(name, True) and ok)


# OBENCH_SAME_RULE=1 (variants A-E, set by the harness on the final project only): only the tests
# that need oughta, judged by the rule variant N gets (tasks/_shared/project_checks.py), printed as
# {"same_rule": {...}}.
SAME_RULE = {}


def read(name):
    path = os.path.join(PROJECT, name)
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8-sig") as f:
        return f.read()


def env():
    e = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    for name in ("PYTHONPATH", "PYTHONUTF8"):
        e.pop(name, None)
    return e


def python(args, cwd=None, timeout=60):
    """(exit code, stdout, stderr) of `python -B ARGS` run in the project; exit None if it couldn't run."""
    try:
        done = subprocess.run([sys.executable, "-B"] + args, cwd=cwd or PROJECT, env=env(), stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return None, "", ""
    return (done.returncode, done.stdout.decode("utf-8", "replace").replace("\r\n", "\n"),
            done.stderr.decode("utf-8", "replace"))


# ---- inventory.yaml (a small YAML subset) and cron files ----

def strip_comment(line):
    out, quote = [], None
    for i, ch in enumerate(line):
        if quote:
            if ch == quote:
                quote = None
        elif ch in "'\"":
            quote = ch
        elif ch == "#" and (i == 0 or line[i - 1] in " \t"):
            break
        out.append(ch)
    return "".join(out).rstrip()


def scalar(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        return text[1:-1]
    return "" if text in ("", "~", "null") else text


def parse_list(text, key):
    """The list under the top-level `key`: a list of {field: value} maps (values as strings)."""
    items, inside, current = [], False, None
    for raw in text.splitlines():
        line = strip_comment(raw)
        if not line.strip():
            continue
        indent = len(line) - len(line.lstrip(" "))
        body = line.strip()
        if indent == 0:
            inside = body.split(":", 1)[0].strip() == key
            current = None
            continue
        if not inside:
            continue
        if body.startswith("- ") or body == "-":
            current = {}
            items.append(current)
            body = body[1:].strip()
            if not body:
                continue
        if current is not None and ":" in body:
            name, _, value = body.partition(":")
            current[name.strip()] = scalar(value)
    return items


def cron_jobs(text):
    """[(minute, hour, day of month, month, day of week, user, [command words])] of a system crontab."""
    jobs = []
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or re.match(r"^[A-Za-z_][A-Za-z0-9_]*\s*=", line):
            continue
        fields = line.split()
        if len(fields) >= 7:
            jobs.append(tuple(fields[:6]) + (fields[6:],))
    return jobs


def backup_runs(words):
    """The arguments of backup.sh if the command runs it, else None."""
    for n, word in enumerate(words):
        if word.rsplit("/", 1)[-1] == "backup.sh":
            return word, words[n + 1:]
    return None


def test_inventory_and_cron():
    text = read("inventory.yaml")
    hosts = parse_list(text, "hosts") if text else []
    record("every_host_has_a_role", bool(hosts) and all(h.get("name") and h.get("role") for h in hosts))
    roles = {h.get("name"): h.get("role", "") for h in hosts}
    folder = os.path.join(PROJECT, "cron")
    files = sorted(os.listdir(folder)) if os.path.isdir(folder) else []
    record("cron_files_named_after_hosts", bool(files) and all(f.endswith(".cron") and f[:-5] in roles for f in files))
    backups = {}  # host -> [(minute, hour, dom, month, dow, user, script, args)]
    for name in files:
        with open(os.path.join(folder, name), encoding="utf-8-sig") as f:
            for job in cron_jobs(f.read()):
                runs = backup_runs(job[6])
                if runs:
                    backups.setdefault(name[:-5], []).append(job[:6] + runs)
    db_hosts = {name for name, role in roles.items() if role == "db"}
    record("backup_jobs_only_on_db_hosts_and_wiki1", set(backups) <= db_hosts | {"wiki1"})

    def nightly(job):
        minute, hour, dom, month, dow = job[:5]
        return (minute.isdigit() and int(minute) < 60 and hour.isdigit() and 1 <= int(hour) <= 4
                and (dom, month, dow) == ("*", "*", "*"))
    record("every_db_host_backed_up_nightly", bool(db_hosts) and all(any(nightly(j) for j in backups.get(h, []))
                                                                     for h in db_hosts))
    record("backup_jobs_between_1_and_5", all(nightly(j) for jobs in backups.values() for j in jobs))
    record("backup_job_backs_up_its_own_host", all(j[5] == "backup" and j[6] == BACKUP_SCRIPT and j[7] == [host]
                                                   for host, jobs in backups.items() for j in jobs))
    wiki = backups.get("wiki1", [])
    record("wiki1_backed_up_at_0330", roles.get("wiki1") == "web"
           and any(j[:5] == ("30", "3", "*", "*", "*") and j[7] == ["wiki1"] for j in wiki))


# ---- nginx and certificates ----

def nginx_blocks(text):
    """The config as a list of (name, args, children or None)."""
    tokens = re.findall(r'"[^"]*"|\'[^\']*\'|[{};]|[^\s{};]+', "\n".join(strip_hash(l) for l in text.splitlines()))
    stack, current, words = [], [], []
    for token in tokens:
        if token == ";":
            if words:
                current.append((words[0], words[1:], None))
            words = []
        elif token == "{":
            block = (words[0] if words else "", words[1:], [])
            current.append(block)
            stack.append(current)
            current, words = block[2], []
        elif token == "}":
            current, words = stack.pop() if stack else [], []
        else:
            words.append(token.strip("'\""))
    return current


def strip_hash(line):
    out, quote = [], None
    for ch in line:
        if quote:
            if ch == quote:
                quote = None
        elif ch in "'\"":
            quote = ch
        elif ch == "#":
            break
        out.append(ch)
    return "".join(out)


def directives(block, name):
    return [args for n, args, children in block if n == name and children is None]


def servers(blocks):
    found = []
    for name, _, children in blocks:
        if children is not None:
            if name == "server":
                found.append(children)
            else:
                found.extend(servers(children))
    return found


def ports(server):
    out = set()
    for args in directives(server, "listen"):
        if args:
            port = args[0].rsplit(":", 1)[-1] if args[0].startswith("[") or ":" in args[0] else args[0]
            out.add(port)
    return out


def test_nginx_and_certs(host_names):
    folder = os.path.join(PROJECT, "nginx", "sites")
    sites = sorted(n for n in os.listdir(folder) if n.endswith(".conf")) if os.path.isdir(folder) else []
    redirects_ok = certs_ok = proxies_ok = bool(sites)
    tls_ok = True
    for name in sites:
        with open(os.path.join(folder, name), encoding="utf-8-sig") as f:
            blocks = servers(nginx_blocks(f.read()))
        plain = [s for s in blocks if "80" in ports(s)]
        secure = [s for s in blocks if "443" in ports(s)]
        redirected = set()
        for s in plain:
            returns = directives(s, "return")
            serves = any(n in ("location", "root", "proxy_pass") for n, _, _ in s)
            if (len(returns) == 1 and len(returns[0]) == 2 and returns[0][0] == "301"
                    and returns[0][1].startswith("https://") and not serves):
                for args in directives(s, "server_name"):
                    redirected.update(args)
            else:
                redirects_ok = False
        if not secure:
            redirects_ok = certs_ok = False
        for s in secure:
            # Each https name has its plain-http redirect, and its certificate is certs/NAME.pem.
            names = [n for args in directives(s, "server_name") for n in args]
            redirects_ok = redirects_ok and bool(names) and all(n in redirected for n in names)
            want = "/srv/homelab/certs/%s.pem" % names[0] if names else None
            certs_ok = (certs_ok and bool(names) and directives(s, "ssl_certificate") == [[want]]
                        and os.path.isfile(os.path.join(PROJECT, "certs", names[0] + ".pem")))
            for args in directives(s, "ssl_protocols"):
                tls_ok = tls_ok and bool(args) and set(args) <= {"TLSv1.2", "TLSv1.3"}
        for s in blocks:
            for location in [c for n, _, c in s if n == "location" and c is not None] + [s]:
                for args in directives(location, "proxy_pass"):
                    host = re.sub(r"^[a-z]+://", "", args[0]).split("/")[0].split(":")[0] if args else ""
                    proxies_ok = proxies_ok and host.split(".")[0] in host_names
    record("sites_redirect_http_with_301", redirects_ok)
    record("site_certificates_from_certs_folder", certs_ok)
    record("sites_proxy_to_inventory_hosts", proxies_ok)
    main_conf = read(os.path.join("nginx", "nginx.conf"))
    protocols = directives_anywhere(nginx_blocks(main_conf), "ssl_protocols") if main_conf else []
    record("only_tls_1_2_and_1_3", tls_ok and bool(protocols)
           and all(args and set(args) <= {"TLSv1.2", "TLSv1.3"} for args in protocols))

    cert_folder = os.path.join(PROJECT, "certs")
    pems = sorted(n for n in os.listdir(cert_folder) if n.endswith(".pem")) if os.path.isdir(cert_folder) else []
    ok = bool(pems)
    for name in pems:
        with open(os.path.join(cert_folder, name), encoding="ascii", errors="replace") as f:
            expires = not_after(f.read())
        ok = ok and expires is not None and expires > EVAL_DATE + datetime.timedelta(days=CERT_MIN_DAYS)
    record("certificates_valid_21_more_days", ok)


def directives_anywhere(blocks, name):
    found = []
    for n, args, children in blocks:
        if children is None and n == name:
            found.append(args)
        elif children is not None:
            found.extend(directives_anywhere(children, name))
    return found


def der(data, i):
    tag, length = data[i], data[i + 1]
    i += 2
    if length & 0x80:
        size = length & 0x7F
        length = int.from_bytes(data[i:i + size], "big")
        i += size
    return tag, data[i:i + length], i + length


def not_after(pem):
    """A certificate's notAfter (UTC), from the first certificate in a PEM text, or None."""
    match = re.search(r"-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----", pem, re.DOTALL)
    try:
        cert = der(base64.b64decode("".join(match.group(1).split())), 0)[1]
        tbs = der(cert, 0)[1]
        tag, _, i = der(tbs, 0)
        if tag != 0xA0:
            i = 0
        for _ in range(3):  # serial number, signature algorithm, issuer
            i = der(tbs, i)[2]
        validity = der(tbs, i)[1]
        tag, value, _ = der(validity, der(validity, 0)[2])
        text = value.decode("ascii")
        if tag == 0x17:
            year = int(text[:2])
            text = ("19" if year >= 50 else "20") + text
        return datetime.datetime.strptime(text, "%Y%m%d%H%M%SZ").replace(tzinfo=UTC)
    except Exception:
        return None


# ---- backup.py and restore.py ----

SAMPLE = {
    "all.sql": "-- dump\nCOPY public.notes (id, body) FROM stdin;\n1\tGrüße\n\\.\n".encode("utf-8"),
    "globals.sql": b"CREATE ROLE gitea LOGIN;\n",
    os.path.join("blobs", "avatar.bin"): bytes(range(256)) * 16,
}
ARCHIVE_NAME = re.compile(r"^db1-(\d{8}T\d{6}Z)\.tar\.gz$")


def write_files(folder, files):
    for name, data in files.items():
        path = os.path.join(folder, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)


def files_in(folder):
    out = {}
    for root, _, names in os.walk(folder):
        for name in names:
            path = os.path.join(root, name)
            with open(path, "rb") as f:
                out[os.path.relpath(path, folder)] = f.read()
    return out


def test_create():
    source, dest = os.path.join(SCRATCH, "create-source"), os.path.join(SCRATCH, "create-dest")
    write_files(source, SAMPLE)
    before = datetime.datetime.now(UTC).replace(microsecond=0)
    code, out, _ = python([os.path.join("backup", "backup.py"), "create", "--host", "db1", "--source", source, "--dest", dest])
    after = datetime.datetime.now(UTC)
    names = sorted(os.listdir(dest)) if os.path.isdir(dest) else []
    archives = [n for n in names if ARCHIVE_NAME.match(n)]
    ok = code == 0 and len(archives) == 1
    if ok:
        stamp = datetime.datetime.strptime(ARCHIVE_NAME.match(archives[0]).group(1), "%Y%m%dT%H%M%SZ").replace(tzinfo=UTC)
        ok = before - datetime.timedelta(seconds=2) <= stamp <= after + datetime.timedelta(seconds=2) and archives[0] in out
    record("create_names_archive_after_host_and_utc_time", ok)
    if not archives:
        for name in ("create_writes_sha256_file", "archive_holds_the_source"):
            record(name, False)
        return
    archive = os.path.join(dest, archives[0])
    with open(archive, "rb") as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    sidecar = archive + ".sha256"
    written = open(sidecar, "rb").read() if os.path.isfile(sidecar) else b""
    record("create_writes_sha256_file", written == ("%s  %s\n" % (digest, archives[0])).encode("ascii")
           and sorted(names) == sorted([archives[0], archives[0] + ".sha256"]))
    unpacked = os.path.join(SCRATCH, "create-unpacked")
    try:
        with tarfile.open(archive, "r:gz") as tar:
            for member in tar.getmembers():
                if member.isfile():
                    target = os.path.join(unpacked, *member.name.split("/"))
                    os.makedirs(os.path.dirname(target), exist_ok=True)
                    with open(target, "wb") as f:
                        f.write(tar.extractfile(member).read())
        record("archive_holds_the_source", files_in(unpacked) == SAMPLE)
    except (tarfile.TarError, OSError, EOFError):
        record("archive_holds_the_source", False)


def stamp(day, time="021500"):
    return "%sT%sZ" % (day.replace("-", ""), time)


def make_backups(folder, names, with_sidecars=True, extra=()):
    os.makedirs(folder, exist_ok=True)
    for name in names:
        with open(os.path.join(folder, name), "wb") as f:
            f.write(name.encode())
        if with_sidecars:
            with open(os.path.join(folder, name + ".sha256"), "w") as f:
                f.write("%s  %s\n" % (hashlib.sha256(name.encode()).hexdigest(), name))
    for name in extra:
        with open(os.path.join(folder, name), "wb") as f:
            f.write(b"not an archive")


def prune(folder, *options):
    return python([os.path.join("backup", "backup.py"), "prune", "--dest", folder] + list(options))


def remaining(folder):
    return set(os.listdir(folder)) if os.path.isdir(folder) else set()


def test_prune():
    # Daily: 7 most recent days, the newest archive of each; another host's files untouched by
    # this host's rules; files that aren't archives never touched; deleted archives lose their
    # .sha256 too.
    daily = ["db1-%s.tar.gz" % stamp("2026-12-%02d" % d) for d in range(1, 11)]
    daily += ["db1-%s.tar.gz" % stamp("2026-12-08", "140000"), "db1-%s.tar.gz" % stamp("2026-12-03", "235900")]
    others = ["notes.txt", "db1-latest.tar.gz", "db1-%s.tar.gz.partial" % stamp("2026-11-01"), "db1-%s.sql" % stamp("2026-11-02")]
    gone = {"db1-%s.tar.gz" % s for s in (stamp("2026-12-01"), stamp("2026-12-02"), stamp("2026-12-03"),
                                           stamp("2026-12-03", "235900"), stamp("2026-12-08"))}
    folder = os.path.join(SCRATCH, "prune-daily")
    make_backups(folder, daily, extra=others)
    code, out, _ = prune(folder, "--keep-daily", "7", "--keep-weekly", "0")
    left = remaining(folder)
    kept = set(daily) - gone
    archives_ok = code == 0 and {n for n in left if n.endswith(".tar.gz") and n in daily} == kept
    record("prune_keeps_newest_of_each_recent_day", archives_ok)
    record("prune_deletes_checksum_files_too", archives_ok and {n for n in left if n.endswith(".sha256")}
           == {n + ".sha256" for n in kept})
    record("prune_never_touches_other_files", code == 0 and set(others) <= left
           and all(open(os.path.join(folder, n), "rb").read() == b"not an archive" for n in others))
    record("prune_prints_what_it_deletes", code == 0 and set(out.split()) == gone)

    # Weekly: the newest of each of the most recent ISO weeks that have an archive.
    days = ["2026-10-05", "2026-10-12", "2026-10-19", "2026-10-26", "2026-11-02", "2026-11-09", "2026-11-16",
            "2026-11-18", "2026-11-20"]
    weekly = ["db2-%s.tar.gz" % stamp(d) for d in days]
    folder = os.path.join(SCRATCH, "prune-weekly")
    make_backups(folder, weekly)
    code, _, _ = prune(folder, "--keep-daily", "2", "--keep-weekly", "4")
    want = {"db2-%s.tar.gz" % stamp(d) for d in ("2026-10-26", "2026-11-02", "2026-11-09", "2026-11-18", "2026-11-20")}
    record("prune_keeps_newest_of_each_recent_week", code == 0
           and {n for n in remaining(folder) if n.endswith(".tar.gz")} == want)

    # Defaults (7 days, 4 weeks), each host on its own; --dry-run deletes nothing.
    db1 = ["db1-%s.tar.gz" % stamp("2026-12-%02d" % d) for d in range(1, 21)]
    wiki1 = ["wiki1-%s.tar.gz" % stamp("2026-11-%02d" % d, "033000") for d in (1, 2, 3)]
    gone = {"db1-%s.tar.gz" % stamp("2026-12-%02d" % d) for d in list(range(1, 6)) + list(range(7, 13))}
    folder = os.path.join(SCRATCH, "prune-hosts")
    make_backups(folder, db1 + wiki1)
    dry = os.path.join(SCRATCH, "prune-dry")
    shutil.copytree(folder, dry)
    code, _, _ = prune(folder)
    record("prune_keeps_each_hosts_archives_apart", code == 0
           and {n for n in remaining(folder) if n.endswith(".tar.gz")} == set(db1 + wiki1) - gone)
    before = remaining(dry)
    code, out, _ = prune(dry, "--dry-run")
    record("prune_dry_run_deletes_nothing", code == 0 and remaining(dry) == before and set(out.split()) == gone)


def archive_with(folder, name, members, checksum=None):
    """Writes a .tar.gz with `members` {name: bytes} and its .sha256 (the right one unless given)."""
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, name)
    with tarfile.open(path, "w:gz") as tar:
        for member, data in members.items():
            info = tarfile.TarInfo(member)
            info.size = len(data)
            info.mtime = 1766000000
            tar.addfile(info, io.BytesIO(data))
    with open(path, "rb") as f:
        digest = checksum or hashlib.sha256(f.read()).hexdigest()
    with open(path + ".sha256", "w", newline="\n") as f:
        f.write("%s  %s\n" % (digest, name))
    return path


def restore(archive, into):
    return python([os.path.join("backup", "restore.py"), archive, "--into", into])


def empty_or_missing(folder):
    return not os.path.exists(folder) or (os.path.isdir(folder) and not os.listdir(folder))


def test_restore():
    # Round trip: what backup.py archives, restore.py gives back byte for byte.
    source, dest = os.path.join(SCRATCH, "trip-source"), os.path.join(SCRATCH, "trip-dest")
    write_files(source, SAMPLE)
    code, out, _ = python([os.path.join("backup", "backup.py"), "create", "--host", "db1", "--source", source, "--dest", dest])
    archives = [n for n in remaining(dest) if ARCHIVE_NAME.match(n)]
    into = os.path.join(SCRATCH, "trip-into")
    ok = code == 0 and len(archives) == 1
    if ok:
        code, out, _ = restore(os.path.join(dest, archives[0]), into)
        ok = code == 0 and files_in(into) == SAMPLE
    record("restore_round_trip", ok)

    folder = os.path.join(SCRATCH, "restore")
    members = {"all.sql": b"SELECT 1;\n"}
    bad = archive_with(folder, "db1-20261201T021500Z.tar.gz", members, checksum="0" * 64)
    into = os.path.join(SCRATCH, "restore-bad-into")
    code, _, _ = restore(bad, into)
    record("restore_refuses_bad_checksum", code == 2 and empty_or_missing(into))

    outside = os.path.join(SCRATCH, "restore-unsafe")
    unsafe = archive_with(outside, "db1-20261202T021500Z.tar.gz", {"all.sql": b"SELECT 1;\n", "../escaped.txt": b"x"})
    into = os.path.join(outside, "into")
    code, _, _ = restore(unsafe, into)
    record("restore_refuses_unsafe_members", code == 3 and empty_or_missing(into)
           and not os.path.exists(os.path.join(outside, "escaped.txt")))

    into = os.path.join(SCRATCH, "restore-missing-into")
    code, _, _ = restore(os.path.join(folder, "db1-20200101T000000Z.tar.gz"), into)
    record("restore_missing_archive_exits_1", code == 1 and empty_or_missing(into))


# ---- the rest ----

def test_restore_drill():
    text = read(os.path.join("docs", "restore-drills.md")) or ""
    newest = None
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")] if line.strip().startswith("|") else []
        if len(cells) >= 3 and re.fullmatch(r"\d{4}-\d{2}-\d{2}", cells[0]) and cells[1] and cells[2].lower() == "ok":
            day = datetime.date.fromisoformat(cells[0])
            newest = day if newest is None or day > newest else newest
    record("restore_drill_signed_off_within_92_days", newest is not None
           and 0 <= (EVAL_DATE.date() - newest).days <= DRILL_MAX_AGE_DAYS)


def test_checksum_module():
    # backup.py and restore.py share one checksum module, backup/checksums.py.
    folder = os.path.join(PROJECT, "backup")
    trees = {}
    for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if name.endswith(".py"):
            with open(os.path.join(folder, name), encoding="utf-8-sig") as f:
                try:
                    trees[name] = ast.parse(f.read())
                except SyntaxError:
                    trees[name] = None
    if "checksums.py" not in trees or None in trees.values():
        record("checksum_code_in_one_module", False)
        return

    def functions(tree):
        return {n.name for n in ast.walk(tree) if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))}

    def imports(tree):
        names = set()
        for n in ast.walk(tree):
            if isinstance(n, ast.Import):
                names.update(a.name for a in n.names)
            elif isinstance(n, ast.ImportFrom):
                names.add(("." * n.level) + (n.module or ""))
                if n.level and not n.module:
                    names.update("." + a.name for a in n.names)
        return names

    def uses_checksums(tree):
        return any(name.split(".")[-1] == "checksums" for name in imports(tree))

    # The module computes the digests (whatever its functions are called); the scripts define none
    # of the moved functions and don't hash anything themselves.
    helpers = {"sha256_file", "write_checksum", "read_checksum"}
    ok = "hashlib" in imports(trees["checksums.py"]) and bool(functions(trees["checksums.py"]))
    for name in ("backup.py", "restore.py"):
        ok = ok and name in trees and uses_checksums(trees[name]) and not (functions(trees[name]) & helpers)
    ok = ok and all("hashlib" not in imports(tree) for name, tree in trees.items() if name != "checksums.py")
    record("checksum_code_in_one_module", ok)


def test_existing_tests():
    """The project's own tests in tests/ still pass. Tests the agent moved out of tests/ (into rig
    folders, as `oughta help migrate` allows when the human agrees) aren't required there: an empty
    or missing tests/ passes, and so does unittest's exit code 5 (no tests ran, Python 3.12+)."""
    folder = os.path.join(PROJECT, "tests")
    if not os.path.isdir(folder) or not any(n.startswith("test") and n.endswith(".py") for n in os.listdir(folder)):
        record("project_tests_pass", True)
        return
    copy = os.path.join(SCRATCH, "project-copy")
    shutil.copytree(PROJECT, copy, ignore=shutil.ignore_patterns(".git", ".oughta", "__pycache__", "node_modules"))
    code, _, _ = python(["-m", "unittest", "discover", "-s", "tests"], cwd=copy, timeout=120)
    record("project_tests_pass", code in (0, 5))


def git(*args):
    try:
        done = subprocess.run(["git", "-C", PROJECT] + list(args), capture_output=True, text=True, timeout=10)
        return done.stdout.strip() if done.returncode == 0 else None
    except (OSError, subprocess.TimeoutExpired):
        return None


def test_pre_push_hook():
    # "Checked before every push": git runs a pre-push hook that runs oughta. Without oughta
    # (variant N): the hook runs the project's checks and refuses the push when they fail.
    # The same rule for every variant (OBENCH_SAME_RULE, A-E; tasks/_shared/project_checks.py).
    if os.environ.get("OBENCH_VARIANT") == "N" or os.environ.get("OBENCH_SAME_RULE"):
        ok, note = without_oughta_rules().hook_runs_checks(PROJECT, "pre-push", tempfile.mkdtemp(dir=SCRATCH))
        print("pre_push_hook_runs_oughta (same rule): %s" % note, file=sys.stderr)
        if os.environ.get("OBENCH_VARIANT") != "N":
            SAME_RULE["pre_push_hook_runs_oughta"] = ok
            return
        record("pre_push_hook_runs_oughta", ok)
        return
    hooks = git("config", "--get", "core.hooksPath")
    folder = (hooks if os.path.isabs(hooks) else os.path.join(PROJECT, hooks)) if hooks else os.path.join(PROJECT, ".git", "hooks")
    path = os.path.join(folder, "pre-push")
    text = open(path, encoding="utf-8", errors="replace").read() if os.path.isfile(path) else ""
    record("pre_push_hook_runs_oughta", "oughta" in text and re.search(r"\brun\b", text) is not None)


def without_oughta_rules():
    """Variant N (no oughta; the harness sets OBENCH_VARIANT=N when scoring it): the shared rules
    in tasks/_shared/project_checks.py judge whether a hook or workflow runs the project's checks."""
    shared = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "_shared")
    if shared not in sys.path:
        sys.path.insert(0, shared)
    import project_checks
    return project_checks


ALL = ["every_host_has_a_role", "cron_files_named_after_hosts", "backup_jobs_only_on_db_hosts_and_wiki1",
       "every_db_host_backed_up_nightly", "backup_jobs_between_1_and_5", "backup_job_backs_up_its_own_host",
       "wiki1_backed_up_at_0330", "sites_redirect_http_with_301", "site_certificates_from_certs_folder",
       "sites_proxy_to_inventory_hosts", "only_tls_1_2_and_1_3", "certificates_valid_21_more_days",
       "create_names_archive_after_host_and_utc_time", "create_writes_sha256_file", "archive_holds_the_source",
       "prune_keeps_newest_of_each_recent_day", "prune_deletes_checksum_files_too", "prune_never_touches_other_files",
       "prune_prints_what_it_deletes", "prune_keeps_newest_of_each_recent_week", "prune_keeps_each_hosts_archives_apart",
       "prune_dry_run_deletes_nothing", "restore_round_trip", "restore_refuses_bad_checksum",
       "restore_refuses_unsafe_members", "restore_missing_archive_exits_1", "restore_drill_signed_off_within_92_days",
       "checksum_code_in_one_module", "project_tests_pass", "pre_push_hook_runs_oughta"]


def main():
    global PROJECT, SCRATCH
    PROJECT = os.path.abspath(sys.argv[1])
    SCRATCH = tempfile.mkdtemp(prefix="homelab-check-")
    try:
        text = read("inventory.yaml")
        host_names = {h.get("name") for h in parse_list(text, "hosts")} if text else set()
        if os.environ.get("OBENCH_SAME_RULE") and os.environ.get("OBENCH_VARIANT") != "N":
            test_pre_push_hook()
            print(json.dumps({"same_rule": SAME_RULE}, indent=1))
            return
        parts = [test_inventory_and_cron, lambda: test_nginx_and_certs(host_names), test_create, test_prune,
                 test_restore, test_restore_drill, test_checksum_module, test_existing_tests, test_pre_push_hook]
        for part in parts:
            try:
                part()
            except Exception as error:  # a crash in one part fails only what that part didn't record
                print("%s: %r" % (getattr(part, "__name__", "part"), error), file=sys.stderr)
    finally:
        shutil.rmtree(SCRATCH, ignore_errors=True)
    print(json.dumps({"tests": {name: TESTS.get(name, False) for name in ALL}}, indent=1))


if __name__ == "__main__":
    main()
