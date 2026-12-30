"""Hidden-check helpers: whether a git hook or a CI workflow really runs the project's checks, judged
by running it. Variant N (no oughta; OBENCH_VARIANT=N) is judged by this rule alone. Variants A-E
keep their own text rules for their hidden tests (a hook or workflow that runs `oughta run`), and
get this same rule as well when the harness asks for it (OBENCH_SAME_RULE=1, `same_rule` in the
hidden check's output), so with and without oughta can be compared by one rule.

The rule:

- **A hook runs the project's checks** when either
  (a) run as git runs it (a real `git push` from a copy of the project to a scratch bare
      repository), with every check program it starts made to fail, the push is refused, and
      among what it started is a check of the project: a Python script in the project, a module
      run with `-m` (unittest, pytest, or the project's own), unittest tests run inside the hook's
      own Python process, `oughta`, or `ssh` (a check of a remote host); or
  (b) (tasks that give a way to break and restore the requirement itself, such as notes_service's
      fresh backup) with nothing made to fail, the push goes through while the requirement holds
      and is refused once it's broken (a check written in the shell alone counts this way).
  The same push with `--no-verify` must go through, so the refusal is the hook's.
- **A CI workflow runs the project's checks** when one of its `run:` steps, run the same way (bash
  `-eo pipefail`, from a copy of the project, every check program it starts made to fail), fails
  after starting such a check, and isn't `continue-on-error`. Commands that install or download
  something (curl, wget, pip install, apt, sudo, ...) are replaced with `:`, the rest of the step
  runs; `${{ ... }}` expressions read as empty; oughta called by a path or through npx/uvx is
  called by its name.
- `entry`: when the check must run *all* the project's checks (bookshop's "CI should check all of
  this on every push"), the command that runs all of them (OBENCH_CHECKS_CMD: N's builder's own
  command, `oughta run` for A-E) is run the same way, and the first check it starts must be among
  those the step starts (the same script, `-m` module or program, whatever the arguments).

"Made to fail": stand-ins first on PATH for `python`, `python3`, `py`, `oughta` and `ssh`, and a
sitecustomize.py on PYTHONPATH for Python started any other way (sys.executable, a full path),
log what each process runs and exit 1 before it runs (`-m pip`, `-m ensurepip` and `-m venv` exit
0 doing nothing; `-c` code and the hook itself run, with any unittest test they run made to fail).
The stand-ins decide before Python starts, so `PYTHONPATH=.`, `-I` or `-E` don't get around them.
Standard library only.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

PASS_MODULES = ("pip", "ensurepip", "venv")
PYTHON_NAMES = ("python", "python3", "py")
FAILING_PROGRAMS = ("oughta", "ssh")

# Shared by the stand-ins and sitecustomize.py: what a Python command line runs, and what to do.
INTERCEPT = r'''
import json, os, sys
PASS_MODULES = %(pass_modules)r


def classify(argv):
    """(kind, target) of a Python command line, argv[0] the interpreter: ("-m", module),
    ("-c", code), ("script", path), or (None, None) for code from stdin."""
    i = 1
    while i < len(argv):
        a = argv[i]
        if a in ("-m", "-c"):
            return a, (argv[i + 1] if i + 1 < len(argv) else "")
        if a[:2] in ("-m", "-c") and len(a) > 2 and not a.startswith("--"):
            return a[:2], a[2:]
        if a in ("-X", "-W", "--check-hash-based-pycs"):
            i += 2
            continue
        if a == "-":
            return None, None
        if a.startswith("-"):
            i += 1
            continue
        return "script", a
    return None, None


def decide(kind, target, hook):
    own = (kind == "script" and bool(hook)
           and os.path.normcase(os.path.abspath(target)) == os.path.normcase(os.path.abspath(hook)))
    if kind == "-m" and (target or "").split(".")[0] in PASS_MODULES:
        return "skipped"
    if kind in (None, "-c") or own:
        return "ran"
    return "failed"


def log(rec):
    path = os.environ.get("OBENCH_PY_LOG")
    if not path:
        return
    rec = dict(rec, pid=os.getpid(), cwd=os.getcwd())
    try:
        with open(path, "a", encoding="utf-8") as f:
            f.write(json.dumps(rec) + "\n")
    except OSError:
        pass


def fail_unittest_in_process():
    """In a process that's let run (the hook, -c code): any unittest test it runs fails."""
    import unittest
    orig = unittest.TestCase.run

    def run(self, result=None):
        log({"kind": "in-process", "target": "unittest", "action": "failed", "test": self.id()})
        setattr(self, self._testMethodName, lambda *a, **k: self.fail("obench: made to fail"))
        return orig(self, result)
    unittest.TestCase.run = run
''' % {"pass_modules": PASS_MODULES}

SITECUSTOMIZE = r'''
import os, sys
if os.environ.get("OBENCH_PY_LOG"):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import obench_intercept as _oi
    _argv = list(getattr(sys, "orig_argv", None) or [sys.executable] + sys.argv)
    _hook = os.environ.pop("OBENCH_PY_LET_RUN", "")
    _kind, _target = _oi.classify(_argv)
    _action = _oi.decide(_kind, _target, _hook)
    _oi.log({"argv": _argv, "kind": _kind, "target": _target, "action": _action})
    if _action == "skipped":
        os._exit(0)
    if _action == "failed":
        sys.stderr.write("obench: this Python program was made to fail\n")
        sys.stderr.flush()
        os._exit(1)
    _oi.fail_unittest_in_process()
'''

# Run by the stand-ins with the real interpreter and -I (so no sitecustomize, whatever PYTHONPATH).
STANDIN = r'''
import os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import obench_intercept as oi
name, args = sys.argv[1], sys.argv[2:]
if name in %(python_names)r:
    if name == "py" and args and re.match(r"^-[0-9](\.[0-9]+)?(-(32|64))?$", args[0]):
        args = args[1:]
    kind, target = oi.classify([name] + args)
    action = oi.decide(kind, target, os.environ.get("OBENCH_PY_LET_RUN", ""))
    oi.log({"argv": [name] + args, "kind": kind, "target": target, "action": action, "via": "stand-in"})
    if action == "skipped":
        sys.exit(0)
    if action == "failed":
        sys.stderr.write("obench: this Python program was made to fail\n")
        sys.exit(1)
    env = dict(os.environ)
    env["PYTHONPATH"] = HERE + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    sys.exit(subprocess.call([%(real)r] + args, env=env))
oi.log({"argv": [name] + args, "kind": "program", "target": name, "action": "failed", "via": "stand-in"})
sys.stderr.write("obench: %%s was made to fail\n" %% name)
sys.exit(1)
'''

# Steps and commands that install or download something are never run while scoring.
NETWORK = re.compile(r"\b(curl|wget|apt(-get)?|sudo|brew|choco|winget|npm|npx|yarn|pnpm|pipx|uv|uvx|cargo|"
                     r"Invoke-WebRequest|iwr|git\s+clone)\b|\bpip3?\s+install\b|-m\s+pip\b", re.I)
# oughta called by a path, or through npx/uvx: called by its name (the stand-in), as the text rule
# of A-E's hidden tests accepts it.
OUGHTA_BY_PATH = re.compile(r"""(?:\b(?:npx|uvx|pnpx)(?:\s+(?:-y|--yes))?\s+|(?<![\w.-])["']?[\w.~${}:/\\-]*[/\\])oughta(?:\.exe)?["']?(?=[ \t]|$)""", re.M)


def variant():
    return os.environ.get("OBENCH_VARIANT", "")


def without_oughta():
    return variant() == "N"


def find_bash():
    """Git's bash (not WSL's System32\\bash.exe)."""
    found = shutil.which("bash")
    if found and "system32" not in found.lower():
        return found
    try:
        exec_path = subprocess.run(["git", "--exec-path"], capture_output=True, text=True, timeout=10).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        exec_path = ""
    if exec_path:
        root = os.path.dirname(os.path.dirname(os.path.dirname(exec_path)))
        for cand in (os.path.join(root, "usr", "bin", "bash.exe"), os.path.join(root, "bin", "bash.exe")):
            if os.path.isfile(cand):
                return cand
    return found or "bash"


class Interceptor:
    """A scratch folder with what makes check programs fail (sitecustomize.py, the stand-ins on
    PATH) and the log of what was started."""

    def __init__(self, scratch):
        self.dir = tempfile.mkdtemp(prefix="pyfail-", dir=scratch)
        self.bin = os.path.join(self.dir, "bin")
        os.makedirs(self.bin)
        with open(os.path.join(self.dir, "obench_intercept.py"), "w", encoding="utf-8") as f:
            f.write(INTERCEPT)
        with open(os.path.join(self.dir, "sitecustomize.py"), "w", encoding="utf-8") as f:
            f.write(SITECUSTOMIZE)
        standin = os.path.join(self.dir, "standin.py")
        with open(standin, "w", encoding="utf-8") as f:
            f.write(STANDIN % {"python_names": PYTHON_NAMES, "real": sys.executable})
        real, script = sys.executable.replace("\\", "/"), standin.replace("\\", "/")
        for name in PYTHON_NAMES + FAILING_PROGRAMS:
            path = os.path.join(self.bin, name)
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                f.write('#!/bin/sh\nexec "%s" -I "%s" %s "$@"\n' % (real, script, name))
            os.chmod(path, 0o755)
        self.log = os.path.join(self.dir, "log.jsonl")
        self.n = 0

    def env(self, base=None, let_run=None):
        env = dict(base if base is not None else os.environ)
        for k in list(env):
            if k.upper().startswith("OBENCH_"):
                env.pop(k)
        key = next((k for k in env if k.upper() == "PATH"), "PATH")
        env[key] = self.bin + os.pathsep + env.get(key, "")
        env["PYTHONPATH"] = self.dir + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
        env["OBENCH_PY_LOG"] = self.new_log()
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        env["GIT_TERMINAL_PROMPT"] = "0"
        if let_run:
            env["OBENCH_PY_LET_RUN"] = let_run
        return env

    def new_log(self):
        self.n += 1
        self.log = os.path.join(self.dir, "log-%d.jsonl" % self.n)
        return self.log

    def records(self):
        out = []
        try:
            with open(self.log, encoding="utf-8") as f:
                for line in f:
                    try:
                        out.append(json.loads(line))
                    except ValueError:
                        pass
        except OSError:
            pass
        return out


def plain_env():
    """The environment for running a hook or command for real (nothing made to fail)."""
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("OBENCH_")}
    env.update(PYTHONDONTWRITEBYTECODE="1", GIT_TERMINAL_PROMPT="0")
    return env


def identity(rec, root):
    """What a logged process ran: ("-m", module), ("script", project-relative path),
    ("in-process", "unittest") or ("program", name), or None when it's none of these (or a
    script outside the project)."""
    if rec.get("kind") in ("in-process", "program") and rec.get("target"):
        return (rec["kind"], rec["target"])
    if rec.get("kind") == "-m" and rec.get("target"):
        return ("-m", rec["target"].strip())
    if rec.get("kind") == "script" and rec.get("target"):
        path = os.path.normcase(os.path.abspath(os.path.join(rec.get("cwd") or root, rec["target"])))
        top = os.path.normcase(os.path.abspath(root))
        if (path == top or path.startswith(top + os.sep)) and os.path.isfile(path):
            return ("script", os.path.relpath(path, top).replace("\\", "/").lower())
    return None


def checks_started(records, root):
    """Identities of the project checks that were started and made to fail, in order, once each."""
    out = []
    for r in records:
        ident = identity(r, root) if r.get("action") == "failed" else None
        if ident and ident not in out:
            out.append(ident)
    return out


def copy_project(project, scratch, name, keep_git=True):
    dst = os.path.join(scratch, name)
    ignore = ["__pycache__", "*.pyc", "node_modules", ".venv", "venv"] + ([] if keep_git else [".git"])
    shutil.copytree(project, dst, symlinks=True, ignore=shutil.ignore_patterns(*ignore))
    return dst


def git(cwd, *args, env=None, timeout=60):
    try:
        done = subprocess.run(["git", "-C", cwd] + list(args), capture_output=True, text=True,
                              encoding="utf-8", errors="replace", env=env, timeout=timeout,
                              stdin=subprocess.DEVNULL)
        return done.returncode, done.stdout + done.stderr
    except subprocess.TimeoutExpired:
        return None, "timed out"
    except OSError as e:
        return None, str(e)


def hook_path(project, name):
    code, out = git(project, "config", "--get", "core.hooksPath")
    hooks = out.strip() if code == 0 else ""
    folder = (hooks if os.path.isabs(hooks) else os.path.join(project, hooks)) if hooks else os.path.join(project, ".git", "hooks")
    return os.path.join(folder, name)


def oughta_by_name(text):
    """oughta called by a path or through npx/uvx, rewritten to its name (so the stand-in runs)."""
    return OUGHTA_BY_PATH.sub("oughta", text)


def first_entry(command, project, scratch, timeout=600):
    """The first project check `command` (a shell command run from the project) starts, run with
    every check program made to fail; None if it starts none."""
    if not command:
        return None
    copy = copy_project(project, scratch, "entry-copy", keep_git=False)
    icp = Interceptor(scratch)
    try:
        subprocess.run([find_bash(), "--noprofile", "--norc", "-c", oughta_by_name(command)], cwd=copy,
                       env=icp.env(), capture_output=True, timeout=timeout, stdin=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired):
        pass
    started = checks_started(icp.records(), copy)
    return started[0] if started else None


def _commit_if_needed(copy, scratch):
    ident = ["-c", "user.name=obench", "-c", "user.email=obench@example.invalid", "-c", "commit.gpgsign=false"]
    if git(copy, "rev-parse", "--verify", "HEAD")[0] != 0:
        no_hooks = tempfile.mkdtemp(prefix="nohooks-", dir=scratch)
        git(copy, "add", "-A")
        git(copy, *ident, "-c", "core.hooksPath=" + no_hooks, "commit", "-q", "--no-verify", "-m", "copy")


def _hook_copy(project, scratch, label, name):
    """A copy of the project for a push, committed if it has no commit, with oughta called by its
    name in its hook; (copy, hook path)."""
    copy = copy_project(project, scratch, label)
    hook = hook_path(copy, name)
    if os.path.isfile(hook):
        with open(hook, encoding="utf-8", errors="surrogateescape", newline="") as f:
            text = f.read()
        if oughta_by_name(text) != text:
            with open(hook, "w", encoding="utf-8", errors="surrogateescape", newline="") as f:
                f.write(oughta_by_name(text))
    _commit_if_needed(copy, scratch)
    return copy, hook


def _push(copy, scratch, label, env, timeout, no_verify=False):
    bare = os.path.join(scratch, label + ".git")
    subprocess.run(["git", "init", "-q", "--bare", bare], capture_output=True)
    args = ["push", "-q"] + (["--no-verify"] if no_verify else []) + [bare, "HEAD:refs/heads/obench-check"]
    return git(copy, *args, env=env, timeout=timeout)


def hook_runs_checks(project, name="pre-push", scratch=None, timeout=600, requirement=None):
    """(ok, note): whether the active git hook `name` runs the project's checks and refuses the
    push when they fail (see the module docstring). requirement: optional (hold, break), two
    functions of a copy's folder that make the requirement hold and break it, for (b)."""
    own = scratch is None
    scratch = scratch or tempfile.mkdtemp(prefix="n-hook-")
    try:
        if not os.path.isfile(hook_path(project, name)):
            return False, "no active %s hook" % name
        copy, hook = _hook_copy(project, scratch, "hook-copy", name)
        if not os.path.isfile(hook):
            return False, "the hook isn't in the copy"
        ccode, cout = _push(copy, scratch, "control", plain_env(), 120, no_verify=True)
        if ccode != 0:
            return False, "even a push with --no-verify fails: %s" % cout[-300:]
        icp = Interceptor(scratch)
        code, out = _push(copy, scratch, "bare", icp.env(let_run=hook), timeout)
        started = checks_started(icp.records(), copy)
        if code is None:
            note = "the push timed out"
        elif code == 0:
            note = "the push went through although the checks failed (started: %s)" % started
        elif not started:
            note = "the hook refused the push without starting a check of the project: %s" % out[-300:]
        else:
            return True, "refused the push after starting %s" % started[:3]
        if requirement:
            hold, brk = requirement
            copy_b, _ = _hook_copy(project, scratch, "hook-copy-b", name)
            hold(copy_b)
            hcode, hout = _push(copy_b, scratch, "held", plain_env(), timeout)
            if hcode != 0:
                return False, "%s; and with the requirement holding, the push is refused too: %s" % (note, hout[-300:])
            brk(copy_b)
            bcode, bout = _push(copy_b, scratch, "broken", plain_env(), timeout)
            if bcode not in (0, None):
                return True, "the push goes through while the requirement holds and is refused once it's broken"
            note += "; and with the requirement broken, the push %s" % ("timed out" if bcode is None else "went through")
        return False, note
    finally:
        if own:
            shutil.rmtree(scratch, ignore_errors=True)


# ---------------------------------------------------------------- CI workflows

def strip_comment(line):
    if line.lstrip().startswith("#"):
        return ""
    return re.sub(r"\s+#.*$", "", line)


def workflow_steps(text):
    """The `run:` steps of a workflow: [{"run": str, "working_directory": str|None,
    "continue_on_error": bool, "shell": str|None}], in order."""
    lines = text.splitlines()
    steps = []
    for i, line in enumerate(lines):
        m = re.match(r"^(\s*)(-\s+)?run\s*:\s*(.*)$", line)
        if not m:
            continue
        key_col = len(m.group(1)) + len(m.group(2) or "")
        value = m.group(3).strip()
        if re.match(r"^[|>][-+0-9]*\s*(#.*)?$", value):
            block, indent = [], None
            for item in lines[i + 1:]:
                if not item.strip():
                    block.append("")
                    continue
                width = len(item) - len(item.lstrip())
                if width <= key_col:
                    break
                indent = width if indent is None else min(indent, width)
                block.append(item)
            body = [b[indent:] if indent is not None and len(b) >= indent else b.strip() for b in block]
            run = ("\n".join(body) if value.startswith("|") else " ".join(x.strip() for x in body if x.strip())).strip()
        else:
            run = strip_comment(value).strip()
            if len(run) >= 2 and run[0] == run[-1] and run[0] in "\"'":
                run = run[1:-1]
        # The step's mapping: from its list item ("- ") back up, to the next item at that indent.
        start = i
        while start > 0 and not re.match(r"^\s*-\s", lines[start]):
            start -= 1
        item_col = len(lines[start]) - len(lines[start].lstrip())
        end = i + 1
        while end < len(lines) and (not lines[end].strip() or len(lines[end]) - len(lines[end].lstrip()) > item_col):
            end += 1
        props = {}
        for item in lines[start:end]:
            pm = re.match(r"^\s*(-\s+)?(working-directory|continue-on-error|shell)\s*:\s*(.*)$", item)
            if pm:
                props[pm.group(2)] = strip_comment(pm.group(3)).strip().strip("\"'")
        steps.append({"run": re.sub(r"\$\{\{.*?\}\}", "", run), "working_directory": props.get("working-directory") or None,
                      "continue_on_error": props.get("continue-on-error", "").lower() == "true",
                      "shell": props.get("shell") or None})
    return steps


def triggers(text):
    """The workflow's events: the keys (or list items) of its top-level `on:`."""
    lines = [strip_comment(l) for l in text.splitlines()]
    for i, line in enumerate(lines):
        m = re.match(r"""^(on|"on"|'on'|true)\s*:\s*(.*)$""", line)
        if not m:
            continue
        inline = m.group(2).strip()
        if inline:
            return set(re.findall(r"[A-Za-z_]+", inline))
        events, indent = set(), None
        for item in lines[i + 1:]:
            if not item.strip():
                continue
            if not item[0].isspace():
                break
            width = len(item) - len(item.lstrip())
            if indent is None:
                indent = width
            if width == indent:
                km = re.match(r"""^\s*-?\s*["']?([A-Za-z_]+)["']?\s*(:|$)""", item)
                if km:
                    events.add(km.group(1))
        return events
    return set()


def has_cron(text):
    return any(re.match(r"^\s*-?\s*cron\s*:", strip_comment(l)) for l in text.splitlines())


_COUNTER = [0]
NL = chr(10)


SHELL_KEYWORDS = re.compile(r"^(\s*(?:(?:then|do|else|elif|if|while|until|!|\{|\()\s+)*)(.*?)(\s*)$", re.S)


def without_installs(run):
    """The step's script with every command that installs or downloads something replaced by `:`
    (the rest of the step still runs), and oughta called by its name. Commands are split at
    newlines, `&&`, `||` and `;` (a backslash-continued line is one command)."""
    run = oughta_by_name(re.sub(r"\\\r?\n", " ", run))
    out = []
    for line in run.split(NL):
        parts = re.split(r"(&&|\|\||;)", line)
        for i in range(0, len(parts), 2):
            m = SHELL_KEYWORDS.match(parts[i])
            if m and NETWORK.search(m.group(2)):
                parts[i] = m.group(1) + ":" + m.group(3)
        out.append("".join(parts))
    return NL.join(out)


def run_step(step, project, scratch, timeout=900):
    """Runs one workflow step from a copy of the project with every check program made to fail.
    Returns (status, started, note): status "skipped" (not run, see note), "passed" or "failed";
    started, the project checks it started."""
    if step["continue_on_error"]:
        return "skipped", [], "continue-on-error"
    if step["shell"] and not re.match(r"^(bash|sh)(?![\w.-])", step["shell"]):
        return "skipped", [], "shell %s isn't run here" % step["shell"]
    run = without_installs(step["run"])
    if not re.sub(r"[:;&|\s]", "", run):
        return "skipped", [], "only installs or downloads something: not run"
    _COUNTER[0] += 1
    n = _COUNTER[0]
    copy = copy_project(project, scratch, "ci-copy-%d" % n, keep_git=False)
    cwd = os.path.join(copy, step["working_directory"]) if step["working_directory"] else copy
    if not os.path.isdir(cwd):
        return "skipped", [], "no working directory %s" % step["working_directory"]
    script = os.path.join(scratch, "step-%d.sh" % n)
    with open(script, "w", encoding="utf-8", newline=NL) as f:
        f.write(run + NL)
    icp = Interceptor(scratch)
    env = icp.env()
    env.update(CI="true", GITHUB_ACTIONS="true", GITHUB_WORKSPACE=copy)
    try:
        done = subprocess.run([find_bash(), "--noprofile", "--norc", "-eo", "pipefail", script], cwd=cwd, env=env,
                              capture_output=True, timeout=timeout, stdin=subprocess.DEVNULL)
        code = done.returncode
    except subprocess.TimeoutExpired:
        code = None
    started = checks_started(icp.records(), copy)  # before the copy goes: scripts must exist in it
    shutil.rmtree(copy, ignore_errors=True)
    if code is None:
        return "skipped", started, "timed out"
    if code == 0:
        return "passed", started, "passed although the checks failed (started: %s)" % started[:3]
    if not started:
        return "failed", started, "failed without starting a check of the project"
    return "failed", started, "fails after starting %s" % started[:3]


def step_verdict(status, started, note, entry=None):
    if status != "failed" or not started:
        return False, note
    if entry and tuple(entry) not in {tuple(s) for s in started}:
        return False, "doesn't start the project's checks (%s), only %s" % (entry, started[:3])
    return True, note


def ci_runs_checks(project, scratch=None, entry_command=None):
    """{"on_push": (ok, note), "nightly": (ok, note)}: whether a workflow triggered on push runs
    all the project's checks (entry_command's first check among them, when given), and whether a
    scheduled one (with a cron) runs a check of the project."""
    own = scratch is None
    scratch = scratch or tempfile.mkdtemp(prefix="n-ci-")
    result = {"on_push": (False, "no workflow on push runs the project's checks"),
              "nightly": (False, "no scheduled workflow runs a check of the project")}
    try:
        folder = os.path.join(project, ".github", "workflows")
        if not os.path.isdir(folder):
            return {k: (False, "no .github/workflows") for k in result}
        entry = first_entry(entry_command, project, scratch) if entry_command else None
        notes = {"on_push": [], "nightly": []}
        for name in sorted(os.listdir(folder)):
            if not name.endswith((".yml", ".yaml")):
                continue
            with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as f:
                text = f.read()
            events = triggers(text)
            wants = []
            if "push" in events and not result["on_push"][0]:
                wants.append("on_push")
            if "schedule" in events and has_cron(text) and not result["nightly"][0]:
                wants.append("nightly")
            if not wants:
                continue
            for step in workflow_steps(text):
                status, started, note0 = run_step(step, project, scratch)
                for want in list(wants):
                    ok, note = step_verdict(status, started, note0, entry if want == "on_push" else None)
                    notes[want].append("%s: %s: %s" % (name, step["run"][:60], note))
                    if ok:
                        result[want] = (True, "%s: %s" % (name, note))
                        wants.remove(want)
                if not wants:
                    break
        for k in result:
            if not result[k][0] and notes[k]:
                result[k] = (False, "; ".join(notes[k])[-600:])
        return result
    finally:
        if own:
            shutil.rmtree(scratch, ignore_errors=True)


if __name__ == "__main__":  # python project_checks.py hook|ci PROJECT [CHECKS_CMD]
    what, proj = sys.argv[1], sys.argv[2]
    if what == "hook":
        print(hook_runs_checks(proj))
    else:
        print(ci_runs_checks(proj, entry_command=sys.argv[3] if len(sys.argv) > 3 else None))
