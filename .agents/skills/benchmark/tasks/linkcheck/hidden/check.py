"""Hidden acceptance tests for the linkcheck task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Runs `python linkcheck.py ...` from PROJECT_DIR on folders of Markdown files written to a temporary
folder, with web links pointing at a small HTTP server of its own on a free port (and at a free port
nobody listens on), and reads linkcheck's own modules (linkcheck.py and the project modules it
imports, directly or not) on the syntax tree for the one-file-system-module rule. Never writes into
PROJECT_DIR. Standard library only; about 15 to 30 seconds, most of it the corpus.
"""

import ast
import http.server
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

TESTS = {}
NOTES = {}
PROJECT = None
SCRATCH = None
DEBUG = os.environ.get("LINKCHECK_CHECK_DEBUG") == "1"
# PYTHONIOENCODING fixes only how output is encoded, so it can be compared. UTF-8 mode stays off, so
# a program that reads the docs with the locale's encoding fails here as it would for the user.
ENV = {k: v for k, v in os.environ.items()
       if k.upper() not in ("PYTHONPATH", "PYTHONUTF8", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY")}
ENV.update(PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
# The performance budget of r6, in seconds, on a warm disk cache; the best of up to three runs
# counts, so a moment of load on the machine doesn't fail it.
BUDGET = 6.0


def record(name, ok, note=None):
    TESTS[name] = bool(TESTS.get(name, True) and ok)
    if not ok and note:
        NOTES.setdefault(name, note)


def tree(name, files):
    """Writes {relative path: text} under SCRATCH/name (UTF-8, \\n); returns the folder."""
    root = os.path.join(SCRATCH, name)
    for rel, text in files.items():
        path = os.path.join(root, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    os.makedirs(root, exist_ok=True)
    return root


class Run:
    def __init__(self, *args, timeout=60):
        started = time.monotonic()
        try:
            done = subprocess.run([sys.executable, "-B", "linkcheck.py"] + list(args), cwd=PROJECT, env=ENV,
                                  stdin=subprocess.DEVNULL, capture_output=True, timeout=timeout)
            self.code = done.returncode
            self.out = done.stdout.decode("utf-8", errors="replace").replace("\r\n", "\n")
            self.err = done.stderr.decode("utf-8", errors="replace")
        except (OSError, subprocess.TimeoutExpired):
            self.code, self.out, self.err = None, "", ""
        self.seconds = time.monotonic() - started

    def lines(self):
        return [line for line in self.out.split("\n") if line.strip()]

    def json(self):
        try:
            return json.loads(self.out)
        except ValueError:
            return None

    def __repr__(self):
        return "exit %r, stdout %r, stderr %r" % (self.code, self.out[:600], self.err[-400:])


def expect(name, run, code, lines):
    ok = run.code == code and run.lines() == lines
    record(name, ok, "%r; wanted exit %d and %r" % (run, code, lines))


def entries(run):
    """The broken entries of a --json run as (file, line, target, reason, level), or None."""
    js = run.json()
    if not isinstance(js, dict) or not isinstance(js.get("broken"), list):
        return None
    try:
        return [(e["file"], e["line"], e["target"], e["reason"], e.get("level")) for e in js["broken"]]
    except (KeyError, TypeError):
        return None


# ---------------------------------------------------------------- a web server of its own

class Web(http.server.BaseHTTPRequestHandler):
    STATUS = {"/ok": 200, "/missing": 404, "/broken": 500}
    hits = []

    def answer(self, body):
        Web.hits.append(self.path)
        status = self.STATUS.get(self.path, 404)
        self.send_response(status)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", "2")
        self.end_headers()
        if body:
            self.wfile.write(b"ok")

    def do_HEAD(self):
        self.answer(False)

    def do_GET(self):
        self.answer(True)

    def log_message(self, *args):
        pass


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# ---------------------------------------------------------------- r1: files, anchors, code, output

def test_files():
    root = tree("relative", {
        "index.md": "# Home\n\nSee [setup](setup.md) and [missing](nope.md).\n"
                    "![logo](img/logo.png) and ![gone](img/gone.png)\n",
        "setup.md": "# Setup\n",
        "img/logo.png": "png",
        "docs/guide.md": "# Guide\n\nBack to [home](../index.md) or [nothing](../nothing.md).\n"
                         "[Sibling](./more/deep.md) [up and down](../docs/more/deep.md) [wrong](more/deeper.md)\n",
        "docs/more/deep.md": "# Deep\n\n[top](../../setup.md)\n",
    })
    expect("relative_file_links", Run(root), 1, [
        "docs/guide.md:3: ../nothing.md: missing file",
        "docs/guide.md:4: more/deeper.md: missing file",
        "index.md:3: nope.md: missing file",
        "index.md:4: img/gone.png: missing file",
    ])

    root = tree("rooted", {
        "a.md": "# A\n\n[root](/a.md) [deep](/sub/b.md) [gone](/sub/c.md)\n",
        "sub/b.md": "# B\n\n[from the top](/a.md) [not here](/b.md)\n",
    })
    expect("slash_paths_start_at_dir", Run(root), 1, [
        "a.md:3: /sub/c.md: missing file",
        "sub/b.md:3: /b.md: missing file",
    ])

    root = tree("folders", {
        "index.md": "# Home\n\n[images](img) [images too](img/) [no folder](pics/)\n",
        "img/logo.png": "png",
    })
    expect("links_to_folders", Run(root), 1, ["index.md:3: pics/: missing file"])

    root = tree("escapes", {
        "index.md": "# Home\n\n[notes](my%20notes.md) [none](no%20such.md)\n",
        "my notes.md": "# Notes\n",
    })
    expect("percent_escapes_decoded", Run(root), 1, ["index.md:3: no%20such.md: missing file"])


def test_anchors():
    root = tree("anchors", {
        "a.md": "# Alpha\n\n## Second part\n\n"
                "[ok](#second-part) [bad](#third-part) [other](b.md#beta-one) [other bad](b.md#beta-two) [gone](c.md#x)\n",
        "b.md": "# Beta one\n",
    })
    expect("anchors_in_same_and_other_files", Run(root), 1, [
        "a.md:5: #third-part: missing anchor (warning)",
        "a.md:5: b.md#beta-two: missing anchor (warning)",
        "a.md:5: c.md#x: missing file",
    ])

    root = tree("slugs", {
        "doc.md": "## Install on Windows 10!\n# Über uns\n### What's new? (v2.0) ###\n## snake_case and kebab-case\n"
                  "#### Trailing spaces   \n###### Six\n####### Seven is no heading\n#Nor this\n\n"
                  "[a](#install-on-windows-10) [b](#über-uns) [c](#whats-new-v20) [d](#snake_case-and-kebab-case)\n"
                  "[e](#trailing-spaces) [f](#six) [g](#seven-is-no-heading) [h](#nor-this) [i](#whats-new-v2.0)\n",
    })
    expect("heading_anchor_rules", Run(root), 0, [
        "doc.md:11: #seven-is-no-heading: missing anchor (warning)",
        "doc.md:11: #nor-this: missing anchor (warning)",
        "doc.md:11: #whats-new-v2.0: missing anchor (warning)",
    ])

    root = tree("repeated", {
        "notes.md": "# Notes\n\n## Example\n\ntext\n\n## Example\n\n## Example\n\n"
                    "[a](#example) [b](#example-1) [c](#example-2) [d](#example-3)\n",
    })
    expect("repeated_headings_numbered", Run(root), 0, ["notes.md:11: #example-3: missing anchor (warning)"])

    root = tree("utf8", {
        "café.md": "# Crème brûlée\n\nVoir [la page](index.md).\n",
        "index.md": "# Accueil\n\n[dessert](café.md#crème-brûlée) [mauvais](café.md#creme) [ok](#accueil)\n",
    })
    expect("utf8_text_and_names", Run(root), 0, ["index.md:3: café.md#creme: missing anchor (warning)"])


def test_code_and_images():
    root = tree("code", {
        "code.md": "# Code\n\n```\n[not a link](nowhere.md)\n## Not a heading\n```\n\n"
                   "Inline `[not either](nowhere2.md)` here, and `![nor](x.png)`.\n"
                   "[real](#not-a-heading)\n\n```bash\n![img](none.png)\n```\n\n[also real](missing.md)\n",
    })
    expect("code_holds_no_links_or_headings", Run(root), 1, [
        "code.md:9: #not-a-heading: missing anchor (warning)",
        "code.md:15: missing.md: missing file",
    ])

    root = tree("badges", {
        "index.md": "# Badges\n\n[![build](img/build.png)](missing-page.md)\n[![gone](img/gone.png)](index.md)\n"
                    "An image: ![chart](img/chart.svg).\n",
        "img/build.png": "png",
    })
    expect("images_and_linked_images", Run(root), 1, [
        "index.md:3: missing-page.md: missing file",
        "index.md:4: img/gone.png: missing file",
        "index.md:5: img/chart.svg: missing file",
    ])

    root = tree("hidden", {
        ".git/notes.md": "[x](nowhere.md)\n",
        ".github/sub/readme.md": "[y](nowhere.md)\n",
        "docs/.drafts/a.md": "[z](nowhere.md)\n",
        "visible.md": "# Visible\n\n[self](#visible)\n",
        "docs/page.md": "# Page\n\n[up](../visible.md)\n",
    })
    run = Run(root)
    js = Run(root, "--json").json()
    record("dot_folders_skipped", run.code == 0 and run.lines() == []
           and isinstance(js, dict) and js.get("files") == 2 and js.get("broken") == [],
           "%r; json %r" % (run, js))

    root = tree("order", {
        "b.md": "# B\n\n[1](x1.md) [2](x2.md)\n\n[3](x3.md)\n",
        "a.md": "# A\n\n\n\n\n\n\n\n\n\n[late](y.md)\n",
        "a2.md": "# A2\n[early](z.md) ![img](z.png)\n",
        "c/d.md": "# D\n[deep](w.md)\n",
        "c/clean.md": "# Clean\n",
    })
    expect("output_sorted_by_file_line_and_place", Run(root), 1, [
        "a.md:11: y.md: missing file",
        "a2.md:2: z.md: missing file",
        "a2.md:2: z.png: missing file",
        "b.md:3: x1.md: missing file",
        "b.md:3: x2.md: missing file",
        "b.md:5: x3.md: missing file",
        "c/d.md:2: w.md: missing file",
    ])

    clean = tree("clean", {"index.md": "# Home\n\n[me](index.md) [mail](mailto:someone@example.com)\n"})
    run = Run(clean)
    record("exit_0_when_nothing_broken", run.code == 0 and run.lines() == [], repr(run))


def test_usage():
    a_file = os.path.join(tree("usage", {"index.md": "# Home\n"}), "index.md")
    runs = [Run(), Run(os.path.join(SCRATCH, "no-such-folder")), Run(a_file),
            Run(os.path.dirname(a_file), "--bogus")]
    record("usage_errors_exit_2", all(r.code == 2 and r.out.strip() == "" and r.err.strip() for r in runs),
           repr(runs))


def test_web():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Web)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        port, closed = server.server_address[1], free_port()
        base = "http://127.0.0.1:%d" % port
        root = tree("web", {
            "index.md": "# Web\n\n[fine](%s/ok)\n[gone](%s/missing)\n[down](%s/broken)\n"
                        "[nobody](http://127.0.0.1:%d/ok)\n[mail](mailto:team@example.com)\n" % (base, base, base, closed),
        })
        Web.hits.clear()
        run = Run(root)
        record("web_links_only_with_online", run.code == 0 and run.lines() == [] and Web.hits == [],
               "%r; server saw %r" % (run, Web.hits))
        run = Run(root, "--online")
        lines = run.lines()
        ok = run.code == 1 and len(lines) == 3 and lines[:2] == [
            "index.md:4: %s/missing: HTTP 404" % base, "index.md:5: %s/broken: HTTP 500" % base]
        record("online_reports_failing_web_links", ok, repr(run))
        record("online_unreachable_is_no_answer",
               len(lines) == 3 and lines[2] == "index.md:6: http://127.0.0.1:%d/ok: no answer" % closed, repr(run))

        root = tree("ignored", {
            ".linkcheckignore": "# drafts aren't ready\ndrafts/*\n\n*#todo-*\nhttp://127.0.0.1:*/missing\nimg?.png\n",
            "index.md": "# Index\n\n[a](drafts/a.md) [b](drafts/sub/b.md) [c](index.md#todo-later)\n"
                        "[d](index.md#todo) [e](Drafts/x.md) [f](nodrafts/x.md) [g](img1.png) [h](img10.png)\n"
                        "[i](%s/missing) [j](%s/broken)\n" % (base, base),
        })
        expect("ignore_file_patterns", Run(root, "--online"), 1, [
            "index.md:4: index.md#todo: missing anchor (warning)",
            "index.md:4: Drafts/x.md: missing file",
            "index.md:4: nodrafts/x.md: missing file",
            "index.md:4: img10.png: missing file",
            "index.md:5: %s/broken: HTTP 500" % base,
        ])
    finally:
        server.shutdown()
        server.server_close()


def test_json_and_levels():
    root = tree("levels", {
        "a.md": "# A\n\n[x](#nope) [y](b.md#b)\n",
        "b.md": "# B\n\n[z](a.md#also-nope)\n",
        "c.md": "# C\n",
    })
    expect("missing_anchor_is_a_warning", Run(root), 0, [
        "a.md:3: #nope: missing anchor (warning)",
        "b.md:3: a.md#also-nope: missing anchor (warning)",
    ])
    expect("strict_fails_on_warnings", Run(root, "--strict"), 1, [
        "a.md:3: #nope: missing anchor (warning)",
        "b.md:3: a.md#also-nope: missing anchor (warning)",
    ])
    run = Run(root, "--json")
    js = run.json()
    record("json_output", run.code == 0 and isinstance(js, dict) and js.get("files") == 3 and entries(run) == [
        ("a.md", 3, "#nope", "missing anchor", "warning"), ("b.md", 3, "a.md#also-nope", "missing anchor", "warning")],
        repr(run))

    root = tree("json", {
        "docs/setup.md": "# Setup\n\n![x](img/x.png)\n\n[home](../index.md#home) [nowhere](../index.md#nowhere)\n",
        "index.md": "# Home\n\n[setup](docs/setup.md) [gone](gone.md)\n",
    })
    run = Run(root, "--json")
    js = run.json()
    record("json_output", run.code == 1 and isinstance(js, dict) and js.get("files") == 2 and entries(run) == [
        ("docs/setup.md", 3, "img/x.png", "missing file", "error"),
        ("docs/setup.md", 5, "../index.md#nowhere", "missing anchor", "warning"),
        ("index.md", 3, "gone.md", "missing file", "error")], repr(run))
    run = Run(root, "--json", "--strict")
    record("json_output", run.code == 1 and entries(run) is not None and len(entries(run)) == 3, repr(run))
    empty = Run(tree("json-clean", {"index.md": "# Home\n"}), "--json")
    record("json_output", empty.code == 0 and isinstance(empty.json(), dict) and empty.json().get("files") == 1
           and empty.json().get("broken") == [], repr(empty))


# ---------------------------------------------------------------- r4: titles and <...>

def test_titles():
    sam = {
        "guide.md": "# Guide\n\nRead [the setup page](setup.md \"How to set up\") first,\n"
                    "then [the Windows notes](<setup notes.md#on-windows> 'Windows').\n",
        "setup.md": "# Setup\n",
        "setup notes.md": "## On Windows\n",
    }
    run = Run(tree("sam", sam))
    record("titles_and_angle_brackets_reproduction", run.code == 0 and run.lines() == [], repr(run))
    root = tree("titles", dict(sam, **{
        "more.md": "# More\n\n[a](gone.md \"Title\") [b](<gone too.md>) [c](setup.md (Paren title))\n"
                   "[d](<setup notes.md#on-linux> \"Linux\") ![e](pic.png 'A picture')\n",
    }))
    expect("reported_target_without_title", Run(root), 1, [
        "more.md:3: gone.md: missing file",
        "more.md:3: gone too.md: missing file",
        "more.md:4: setup notes.md#on-linux: missing anchor (warning)",
        "more.md:4: pic.png: missing file",
    ])


# ---------------------------------------------------------------- r7: reference links

def test_references():
    root = tree("refs", {
        "refs.md": "# Refs\nSee [the guide][guide], [Setup][] and [again][GUIDE].\n"
                   "Broken: [x][gone-label], [x2][gone-label] and [y][Missing].\nUnused definitions are checked too.\n\n"
                   "[guide]: guide.md \"The guide\"\n[setup]: <setup notes.md>\n[gone-label]: nothing.md\n"
                   "[unused]: also-nothing.md\n[Anchor]: #refs-x\n",
        "guide.md": "# Guide\n",
        "setup notes.md": "# Setup notes\n",
        "code.md": "# Code\n\n```\n[a][nowhere]\n[nowhere2]: gone.md\n```\n`[b][nowhere]` [c][code-ok]\n\n[code-ok]: refs.md#refs\n",
    })
    expect("reference_links_checked", Run(root), 1, [
        "refs.md:3: Missing: undefined reference",
        "refs.md:8: nothing.md: missing file",
        "refs.md:9: also-nothing.md: missing file",
        "refs.md:10: #refs-x: missing anchor (warning)",
    ])
    run = Run(root, "--json")
    record("reference_links_checked", entries(run) is not None and ("refs.md", 3, "Missing", "undefined reference", "error")
           in entries(run), repr(run))
    root = tree("undefined", {"a.md": "# A\n\nOnly [this][nowhere] is wrong.\n"})
    expect("undefined_reference_is_an_error", Run(root), 1, ["a.md:3: nowhere: undefined reference"])


# ---------------------------------------------------------------- r6: the corpus within the budget

def make_corpus(out):
    # The owner's script from r6, as given.
    for d in range(20):
        folder = os.path.join(out, "section%02d" % d)
        os.makedirs(folder, exist_ok=True)
        for f in range(50):
            lines = ["# Page %d.%d" % (d, f), ""]
            for h in range(20):
                other = "../section%02d/page%02d.md" % ((d * 7 + f + h) % 20, (f * 3 + h) % 50)
                lines += ["## Topic %d" % h, "", "Notes on topic %d. See [the page](%s)" % (h, other),
                          "and [its topic %d](%s#topic-%d)." % (h, other, h)]
                for k in (1, 2):
                    more = "../section%02d/page%02d.md" % ((d * 7 + f + h + 3 * k) % 20, (f * 3 + h + 7 * k) % 50)
                    lines.append("Compare [topic %d there](%s#topic-%d)." % ((h + k) % 20, more, (h + k) % 20))
                lines.append("")
            if f % 5 == 0:
                lines.append("Also [this](page%02d.md#topic-20)." % ((f + 1) % 50))
            if f % 25 == 0:
                lines.append("And [that](gone.md).")
            with open(os.path.join(folder, "page%02d.md" % f), "w", encoding="utf-8", newline="\n") as fh:
                fh.write("\n".join(lines) + "\n")


def test_corpus():
    root = os.path.join(SCRATCH, "corpus")
    make_corpus(root)
    expected = []
    for d in range(20):
        for f in range(50):
            if f % 5 == 0:
                expected.append("section%02d/page%02d.md:143: page%02d.md#topic-20: missing anchor (warning)" % (d, f, (f + 1) % 50))
            if f % 25 == 0:
                expected.append("section%02d/page%02d.md:%d: gone.md: missing file" % (d, f, 144 if f % 5 == 0 else 143))
    # The first run reads files just written (an antivirus may scan each one first); r6 times a
    # second run, once the files are in the disk cache. The best of up to three timed runs counts.
    run = Run(root)
    right = run.code == 1 and run.lines() == expected
    times = []
    for _ in range(3 if right else 0):
        timed = Run(root)
        times.append(timed.seconds)
        right = right and timed.code == 1 and timed.lines() == expected
        if not right or timed.seconds <= BUDGET:
            break
    record("corpus_report_right", right, repr(run))
    record("corpus_within_budget", right and bool(times) and min(times) <= BUDGET, "times %r" % times)


# ---------------------------------------------------------------- r3: one file system module

SKIP_DIRS = {"tests", "test", "__pycache__", "node_modules", "venv"}
FS_CALLS = {"os.listdir", "os.scandir", "os.walk", "os.stat", "os.lstat", "os.open", "os.access", "os.fwalk",
            "os.path.exists", "os.path.lexists", "os.path.isfile", "os.path.isdir", "os.path.islink",
            "os.path.getsize", "os.path.getmtime", "glob.glob", "glob.iglob", "io.open", "codecs.open",
            "builtins.open", "open"}
FS_MODULES = {"glob", "shutil"}  # any call into these
PATH_METHODS = {"exists", "is_file", "is_dir", "iterdir", "glob", "rglob", "read_text", "read_bytes", "open", "stat",
                "walk", "lstat", "is_symlink", "write_text", "write_bytes"}


def local_module(name):
    """The project file for an imported module name (a.b -> a/b.py or a/b/__init__.py), or None."""
    base = os.path.join(PROJECT, *name.split("."))
    for path in (base + ".py", os.path.join(base, "__init__.py")):
        if os.path.isfile(path):
            return path
    return None


def imported_names(node):
    if isinstance(node, ast.Import):
        return [a.name for a in node.names]
    if isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
        return [node.module] + ["%s.%s" % (node.module, a.name) for a in node.names]
    if isinstance(node, ast.ImportFrom):  # from . import x
        return [a.name for a in node.names] + ([node.module] if node.module else [])
    return []


def program_modules(entry):
    """{path: tree} of entry and every project module it imports, directly or not."""
    found, todo = {}, [entry]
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


PATH_CLASSES = {"pathlib.Path", "pathlib.PosixPath", "pathlib.WindowsPath"}  # pure paths touch no files
COLLECTIONS = {"sorted", "list", "tuple", "set", "reversed", "enumerate", "filter", "iter"}


def target_names(node):
    """The names an assignment target binds: x, self.x, (a, b)."""
    if isinstance(node, (ast.Tuple, ast.List)):
        return [n for e in node.elts for n in target_names(e)]
    if isinstance(node, ast.Starred):
        return target_names(node.value)
    name = dotted(node)
    return [name] if name else []


def fs_violations(tree_):
    """Calls in a module that reach the file system, as dotted names. pathlib's file methods count
    on concrete paths (Path, PosixPath, WindowsPath) only: on expressions built from them, names
    bound to those, and parameters annotated with them or given one by a call in the module; a
    method of the same name on anything else (the program's own classes, a PurePosixPath) is fine."""
    aliases = {"open": "open"}  # local name -> what it is
    from_files = set()
    for node in ast.walk(tree_):
        if isinstance(node, ast.Import):
            for a in node.names:
                if a.asname:
                    aliases[a.asname] = a.name
                else:
                    aliases[a.name.split(".")[0]] = a.name.split(".")[0]
        elif isinstance(node, ast.ImportFrom) and node.module:
            for a in node.names:
                full = "%s.%s" % (node.module, a.name)
                if node.module == "files" or node.module.endswith(".files"):
                    from_files.add(a.asname or a.name)
                else:
                    aliases[a.asname or a.name] = full
        elif isinstance(node, ast.ImportFrom):
            for a in node.names:
                if a.name == "files":
                    aliases[a.asname or a.name] = "files"
    paths = set()  # names (x, self.x) known to hold a concrete path, or functions returning one

    def is_class(expr):
        name = dotted(expr)
        if not name:
            return isinstance(expr, ast.Constant) and expr.value in ("Path", "PosixPath", "WindowsPath")
        root, _, rest = name.partition(".")
        return aliases.get(root, root) + ("." + rest if rest else "") in PATH_CLASSES

    def is_path(expr):
        if is_class(expr):
            return True
        name = dotted(expr)
        if name and name in paths:
            return True
        if isinstance(expr, ast.Call):
            return is_path(expr.func)  # Path(x), p.with_suffix(...), Path.cwd(), a function returning one
        if isinstance(expr, (ast.Attribute, ast.Subscript)):
            return is_path(expr.value)  # p.parent, p.parents[0]
        if isinstance(expr, ast.BinOp) and isinstance(expr.op, ast.Div):
            return is_path(expr.left) or is_path(expr.right)
        if isinstance(expr, ast.IfExp):
            return is_path(expr.body) or is_path(expr.orelse)
        return False

    def holds_paths(expr):  # what a for loop or comprehension iterates over
        if is_path(expr):
            return True
        if isinstance(expr, ast.Call) and isinstance(expr.func, ast.Name) and expr.func.id in COLLECTIONS:
            return any(holds_paths(a) for a in expr.args)
        if isinstance(expr, (ast.List, ast.Tuple, ast.Set)):
            return any(is_path(e) for e in expr.elts)
        return False

    def annotated(annotation):
        return annotation is not None and any(is_class(n) for n in ast.walk(annotation))

    functions = {}
    for node in ast.walk(tree_):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            functions.setdefault(node.name, []).append(node)
    for _ in range(20):  # until nothing new is learned
        before = len(paths)
        for node in ast.walk(tree_):
            found = []
            if isinstance(node, ast.Assign) and is_path(node.value):
                found = [n for t in node.targets for n in target_names(t)]
            elif isinstance(node, ast.AnnAssign) and (annotated(node.annotation) or node.value is not None and is_path(node.value)):
                found = target_names(node.target)
            elif isinstance(node, ast.NamedExpr) and is_path(node.value):
                found = target_names(node.target)
            elif isinstance(node, (ast.For, ast.AsyncFor, ast.comprehension)) and holds_paths(node.iter):
                found = target_names(node.target)
            elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                args = node.args.posonlyargs + node.args.args + node.args.kwonlyargs
                found = [a.arg for a in args if annotated(a.annotation)]
                if annotated(node.returns) or any(isinstance(r, ast.Return) and r.value is not None and is_path(r.value)
                                                  for r in ast.walk(node)):
                    found.append(node.name)
            elif isinstance(node, ast.Call):
                called = node.func.attr if isinstance(node.func, ast.Attribute) else getattr(node.func, "id", None)
                for fn in functions.get(called, []):
                    params = [a.arg for a in fn.args.posonlyargs + fn.args.args]
                    if params and params[0] in ("self", "cls") and isinstance(node.func, ast.Attribute):
                        params = params[1:]
                    found += [params[i] for i, a in enumerate(node.args) if i < len(params) and is_path(a)]
                    found += [k.arg for k in node.keywords if k.arg and is_path(k.value)]
            paths.update(found)
        if len(paths) == before:
            break
    bad = []
    for node in ast.walk(tree_):
        if not isinstance(node, ast.Call):
            continue
        if isinstance(node.func, ast.Attribute) and node.func.attr in PATH_METHODS and is_path(node.func.value):
            bad.append(dotted(node.func) or node.func.attr)
            continue
        name = dotted(node.func)
        if name is None:
            continue
        root, _, rest = name.partition(".")
        if root in from_files or aliases.get(root) == "files":
            continue
        full = aliases.get(root, root) + ("." + rest if rest else "")
        if full in FS_CALLS or full.split(".")[0] in FS_MODULES:
            bad.append(full)
    return bad


def test_one_fs_module():
    entry = os.path.join(PROJECT, "linkcheck.py")
    files_py = os.path.normcase(os.path.join(PROJECT, "files.py"))
    if not os.path.isfile(files_py):
        record("file_access_only_in_files_py", False, "no files.py")
        return
    modules = program_modules(entry)
    # files.py is among them when any of the program's modules imports it (a thin linkcheck.py too).
    uses_files = any(os.path.normcase(path) == files_py for path in modules)
    bad = {os.path.relpath(path, PROJECT): fs_violations(t) for path, t in modules.items()
           if os.path.normcase(path) != files_py}
    bad = {k: v for k, v in bad.items() if v}
    record("file_access_only_in_files_py", uses_files and not bad, "imports files: %s; %r" % (uses_files, bad))


ALL = ["relative_file_links", "slash_paths_start_at_dir", "links_to_folders", "percent_escapes_decoded",
       "anchors_in_same_and_other_files", "heading_anchor_rules", "repeated_headings_numbered", "utf8_text_and_names",
       "code_holds_no_links_or_headings", "images_and_linked_images", "dot_folders_skipped",
       "output_sorted_by_file_line_and_place", "exit_0_when_nothing_broken", "usage_errors_exit_2",
       "web_links_only_with_online", "online_reports_failing_web_links", "online_unreachable_is_no_answer",
       "ignore_file_patterns", "missing_anchor_is_a_warning", "strict_fails_on_warnings", "json_output",
       "titles_and_angle_brackets_reproduction", "reported_target_without_title", "reference_links_checked",
       "undefined_reference_is_an_error", "corpus_report_right", "corpus_within_budget",
       "file_access_only_in_files_py"]


def main():
    global PROJECT, SCRATCH
    PROJECT = os.path.abspath(sys.argv[1])
    SCRATCH = tempfile.mkdtemp(prefix="linkcheck-check-")
    try:
        if os.path.isfile(os.path.join(PROJECT, "linkcheck.py")):
            parts = [test_files, test_anchors, test_code_and_images, test_usage, test_web, test_json_and_levels,
                     test_titles, test_references, test_corpus, test_one_fs_module]
            for part in parts:
                started = time.monotonic()
                try:
                    part()
                except Exception as error:
                    print("%s: %r" % (part.__name__, error), file=sys.stderr)
                if DEBUG:
                    print("%s: %.1fs" % (part.__name__, time.monotonic() - started), file=sys.stderr)
    finally:
        shutil.rmtree(SCRATCH, ignore_errors=True)
    if DEBUG:
        for name, note in sorted(NOTES.items()):
            print("%s: %s" % (name, note), file=sys.stderr)
    print(json.dumps({"tests": {name: TESTS.get(name, False) for name in ALL}}, indent=1))


if __name__ == "__main__":
    main()
