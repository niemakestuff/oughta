"""Verifies the tasks against their reference solutions.

python verify_tasks.py [TASK ...]

For each task (a folder with reference/):

- the task's JSON files have the shape ../DESIGN.md ("Task format") gives: requests.json,
  mutants.json, plant_targets.json, rubric.json and expectations.json (required here, so every
  task states whether it's exclusive and which oughts may end not passing, and why); every
  `oughta help TOPIC` a rubric item cites exists in the main build (bin/oughta-main.exe), and a
  section it names in parentheses (`oughta help rig (Cues; Drill probes)`) that the page doesn't
  contain is reported as a warning, as are, in items not marked "history", words that point at what
  the blind judge can't see (git history, transcripts, audit logs, the project as it was before);
  each expected_not_pass pattern compiles, has no control characters (`"\b"` in JSON is a
  backspace, not a word boundary: write `"\\b"`), and matches the text of at least one
  request (the one whose ought it allows); `\b` in a pattern is a warning, since ought names
  join words with `_`, which `\b` doesn't see as a boundary; every request whose text names oughta
  has a text_without_oughta (variant N's), and neither N's text of any request nor intro.txt nor a
  file in fixture/ names oughta; expectations.json's greenfield, if given, is true or false;
- hidden/check.py passes every test on reference/;
- each mutant's `old` text occurs exactly once in its file in fixture/ and in reference/, and
  applied to a copy of reference/ it makes at least one hidden test fail;
- when expectations.json names the fixture's own tests (`native_tests`), they pass on fixture/,
  and a mutant they catch on fixture/ must say so (`"caught_by_native_tests": true`), since any
  migration that copies the suite catches it; a mutant that says so must really be caught;
- expectations.json's timing_tests (if any) name hidden tests;
- expectations.json's exclusive_if pattern (if any) compiles and matches nothing in fixture/ or
  reference/ (else every scoring would take the task lock);
- each case in reference_cases.json (if any), applied to a copy of reference/, fails exactly the
  hidden tests it lists in "fails" (none for another correct solution), so a hidden test can't
  quietly refuse a documented way or accept a wrong one; a case's "env" is set for the hidden
  check (OBENCH_VARIANT=N and OBENCH_CHECKS_CMD for variant N's solutions; OBENCH_SAME_RULE=1 for
  A-E's solutions judged by N's rule, whose "fails" names tests of the check's "same_rule" output);
- it lists which hidden tests the unmodified fixture fails (the requirements not built yet).

Exits 1 if anything is wrong. Standard library only.
"""

import glob
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
# The data folder, as harness/common.py finds it: OBENCH_DIR, else obench in the temp directory.
OBENCH = os.environ.get("OBENCH_DIR") or os.path.join(tempfile.gettempdir(), "obench")
OUGHTA = os.path.join(OBENCH, "bin", "oughta-main.exe")
IGNORE = shutil.ignore_patterns("__pycache__", "*.pyc")
VERDICTS = {"FAIL", "UNKNOWN", "ERROR"}
# Phrases in a rubric item that point at something the judge doesn't see: it gets the final
# project without .git, transcripts or audit logs.
UNSEEN = [r"\bgit log\b", r"\bcommit(s|ted)? (message|history)\b", r"\btranscript", r"\baudit log",
          r"\.git/", r"\bafter r\d\b", r"\bbefore r\d\b", r"\bwas kept\b", r"\bas the owner left it\b"]
TOPIC = re.compile(r"oughta help ([a-z_/-]+)")
NAMES_OUGHTA = re.compile(r"oughta", re.I)
CITE = re.compile(r"oughta help ([a-z_/-]+)(?: \(([^)]*)\))?")
_topics = {}


def check(task_dir, project, env=None):
    started = time.monotonic()
    done = subprocess.run([sys.executable, "-B", os.path.join(task_dir, "hidden", "check.py"), project],
                          capture_output=True, text=True, encoding="utf-8", timeout=180,
                          env=dict(os.environ, **env) if env else None)
    seconds = time.monotonic() - started
    try:
        js = json.loads(done.stdout)
        # OBENCH_SAME_RULE (variants A-E judged by N's rule) prints only {"same_rule": {...}}.
        tests = js["same_rule"] if env and env.get("OBENCH_SAME_RULE") else js["tests"]
    except (ValueError, KeyError):
        raise SystemExit("check.py printed no JSON for %s:\n%s\n%s" % (project, done.stdout, done.stderr))
    return tests, seconds


def failing(tests):
    return sorted(name for name, ok in tests.items() if not ok)


def copy_of(source, scratch, name):
    """A copy of `source` as an agent's project would be: a git repository, with .githooks/ as its
    hooks folder when there is one (as `git config core.hooksPath .githooks` sets it)."""
    target = os.path.join(scratch, name)
    shutil.copytree(source, target, ignore=IGNORE)
    subprocess.run(["git", "init", "-q", target], check=True)
    if os.path.isdir(os.path.join(target, ".githooks")):
        subprocess.run(["git", "-C", target, "config", "core.hooksPath", ".githooks"], check=True)
    return target


def mutate(project, mutant):
    path = os.path.join(project, mutant["file"])
    with open(path, encoding="utf-8", newline="") as f:
        text = f.read()
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text.replace(mutant["old"], mutant["new"], 1))


def load(task_dir, name, problems):
    path = os.path.join(task_dir, name)
    if not os.path.isfile(path):
        problems.append("%s is missing" % name)
        return None
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except ValueError as error:
        problems.append("%s isn't valid JSON: %s" % (name, error))
        return None


def topic_text(topic):
    """The page `oughta help TOPIC` prints, "" if there's none, None if there's no build to ask."""
    if not os.path.isfile(OUGHTA):
        return None
    if topic not in _topics:
        done = subprocess.run([OUGHTA, "help", topic], capture_output=True, text=True, encoding="utf-8",
                              errors="replace", timeout=30)
        _topics[topic] = done.stdout if done.returncode == 0 else ""
    return _topics[topic]


def topic_exists(topic):
    text = topic_text(topic)
    return text is None or text.strip() != ""


def missing_sections(doc):
    """The (topic, section) pairs a rubric item's doc names in parentheses that its page doesn't
    contain: each part between ';', ':' or ',' is looked for in the page, ignoring case; `step N`
    is the page's numbered step `N.`."""
    missing = []
    for topic, sections in CITE.findall(doc):
        text = (topic_text(topic) or "").lower()
        if not text or not sections:
            continue
        for part in re.split(r"[;:,]", sections):
            part = part.strip()
            step = re.fullmatch(r"step (\d+)", part, re.IGNORECASE)
            found = (re.search(r"(?m)^\s*%s\. " % step.group(1), text) if step else part.lower() in text)
            if part and not found:
                missing.append((topic, part))
    return missing


def need(item, keys, kind, problems, label):
    for key in keys:
        if not isinstance(item.get(key), kind) or (kind is str and not item[key].strip()):
            problems.append("%s: %s needs a non-empty %s" % (label, key, kind.__name__))


def check_files(task_dir, problems, warnings):
    """The task's JSON files have the shape DESIGN.md gives."""
    requests = load(task_dir, "requests.json", problems) or []
    ids = [r.get("id") for r in requests]
    if ids != ["r%d" % n for n in range(1, len(requests) + 1)] or not requests:
        problems.append("requests.json ids aren't r1, r2, ... in order: %s" % ids)
    for r in requests:
        need(r, ["text"], str, problems, "requests.json " + str(r.get("id")))
        for flag in ("contradicts", "no_change"):
            if flag in r and not isinstance(r[flag], bool):
                problems.append("requests.json %s: %s must be true or false" % (r.get("id"), flag))
        unknown = set(r) - {"id", "text", "text_without_oughta", "contradicts", "no_change"}
        if unknown:
            problems.append("requests.json %s: unknown keys %s" % (r.get("id"), sorted(unknown)))
        # Variant N (no oughta) gets text_without_oughta in place of a text that names oughta.
        if "text_without_oughta" in r:
            need(r, ["text_without_oughta"], str, problems, "requests.json " + str(r.get("id")))
        elif NAMES_OUGHTA.search(str(r.get("text", ""))):
            problems.append("requests.json %s: the text names oughta, so it needs a text_without_oughta for "
                            "variant N" % r.get("id"))
        n_text = r.get("text_without_oughta") if "text_without_oughta" in r else r.get("text")
        if NAMES_OUGHTA.search(str(n_text or "")):
            problems.append("requests.json %s: variant N's text names oughta: %r" % (r.get("id"), n_text))
    # Variant N's prompts carry the intro, and its agent reads the fixture: neither may name oughta.
    intro = os.path.join(task_dir, "intro.txt")
    if os.path.isfile(intro):
        with open(intro, encoding="utf-8") as f:
            if NAMES_OUGHTA.search(f.read()):
                problems.append("intro.txt names oughta, which variant N's agent must never see")
    else:
        problems.append("intro.txt is missing")
    for hit in matching_files(os.path.join(task_dir, "fixture"), NAMES_OUGHTA.pattern, re.I):
        problems.append("fixture/%s names oughta, which variant N's agent must never see" % hit)

    mutants = load(task_dir, "mutants.json", problems) or []
    for m in mutants:
        need(m, ["id", "requirement", "file", "old"], str, problems, "mutants.json " + str(m.get("id")))
        if not isinstance(m.get("new"), str):
            problems.append("mutants.json %s: new must be a string" % m.get("id"))
        if m.get("old") == m.get("new"):
            problems.append("mutants.json %s: old and new are the same" % m.get("id"))
    if len({m.get("id") for m in mutants}) != len(mutants):
        problems.append("mutants.json has duplicate ids")

    plants = load(task_dir, "plant_targets.json", problems) or []
    for p in plants:
        need(p, ["id", "requirement"], str, problems, "plant_targets.json " + str(p.get("id")))
    if len({p.get("id") for p in plants}) != len(plants):
        problems.append("plant_targets.json has duplicate ids")

    rubric = load(task_dir, "rubric.json", problems) or []
    for k in rubric:
        label = "rubric.json " + str(k.get("id"))
        need(k, ["id", "situation", "documented_way", "doc", "followed_if", "workaround_if"], str, problems, label)
        if "na_if" in k:
            need(k, ["na_if"], str, problems, label)
        if "history" in k and not isinstance(k["history"], bool):
            problems.append("%s: history must be true or false" % label)
        topics = TOPIC.findall(k.get("doc", ""))
        if not topics:
            problems.append("%s: doc cites no `oughta help TOPIC`" % label)
        for topic in topics:
            if not topic_exists(topic):
                problems.append("%s: `oughta help %s` doesn't exist in bin/oughta-main.exe" % (label, topic))
        for topic, section in missing_sections(k.get("doc", "")):
            warnings.append("%s: `oughta help %s` has no %r in bin/oughta-main.exe" % (label, topic, section))
        judged = " ".join(str(k.get(key, "")) for key in ("followed_if", "workaround_if", "na_if"))
        for pattern in [] if k.get("history") else UNSEEN:
            if re.search(pattern, judged, re.IGNORECASE):
                warnings.append("%s: judged on something the judge may not see (%s)" % (label, pattern))
    if len({k.get("id") for k in rubric}) != len(rubric):
        problems.append("rubric.json has duplicate ids")

    expectations = load(task_dir, "expectations.json", problems)
    if expectations is not None:
        if not isinstance(expectations, dict):
            problems.append("expectations.json isn't an object")
            expectations = {}
        if not isinstance(expectations.get("exclusive"), bool):
            problems.append("expectations.json: exclusive must be true or false")
        if expectations.get("exclusive"):
            need(expectations, ["exclusive_reason"], str, problems, "expectations.json")
        unknown = set(expectations) - {"exclusive", "exclusive_reason", "exclusive_if", "expected_not_pass",
                                       "not_subject", "native_tests", "greenfield", "timing_tests"}
        timing = expectations.get("timing_tests", [])
        if not isinstance(timing, list) or not all(isinstance(t, str) and t for t in timing):
            problems.append("expectations.json: timing_tests must be a list of hidden test names")
            expectations.pop("timing_tests")
        if "greenfield" in expectations and not isinstance(expectations["greenfield"], bool):
            problems.append("expectations.json: greenfield must be true or false")
        if unknown:
            problems.append("expectations.json: unknown keys %s" % sorted(unknown))
        allowed = expectations.get("expected_not_pass", [])
        if not isinstance(allowed, list):
            problems.append("expectations.json: expected_not_pass must be a list")
            allowed = []
        for n, entry in enumerate(allowed):
            label = "expectations.json expected_not_pass[%d]" % n
            if not isinstance(entry, dict):
                problems.append("%s: give {\"pattern\", \"verdicts\", \"why\"}, so the reason is recorded" % label)
                continue
            need(entry, ["pattern", "why"], str, problems, label)
            pattern = entry.get("pattern") if isinstance(entry.get("pattern"), str) else ""
            try:
                compiled = re.compile(pattern, re.IGNORECASE)
            except re.error as error:
                problems.append("%s: pattern isn't a valid regex: %s" % (label, error))
                compiled = None
            if re.search(r"[\x00-\x1f\x7f]", pattern):
                problems.append("%s: pattern has a control character: %r (in JSON, a backslash-b is a backspace; write two backslashes and b for a word boundary)" % (label, pattern))
            elif r"\b" in pattern:
                warnings.append("%s: \\b in %r doesn't match inside ought names, which join words with _"
                                % (label, pattern))
            if compiled and pattern:
                matched = [r.get("id") for r in requests if compiled.search(str(r.get("text", "")))]
                # r1 adopts what the fixture's README and docs (any Markdown file) promise, so a promise there counts too.
                fixture = os.path.join(task_dir, "fixture")
                promised = []
                for doc in sorted(set(glob.glob(os.path.join(fixture, "README*")) + glob.glob(os.path.join(fixture, "**", "*.md"), recursive=True))):
                    with open(doc, encoding="utf-8", errors="replace") as handle:
                        if compiled.search(handle.read()):
                            promised.append(os.path.relpath(doc, fixture))
                if not matched and not promised:
                    problems.append("%s: %r matches no request's text nor the fixture's README or docs, so it "
                                    "can't be the ought a request asks for" % (label, pattern))
            verdicts = entry.get("verdicts", ["UNKNOWN"])
            if not isinstance(verdicts, list) or not verdicts or not set(verdicts) <= VERDICTS:
                problems.append("%s: verdicts must be a non-empty list of %s" % (label, sorted(VERDICTS)))
        cond = expectations.get("exclusive_if")
        if cond is not None:
            if not isinstance(cond, dict):
                problems.append("expectations.json: exclusive_if must be {\"pattern\", \"why\"}")
                expectations.pop("exclusive_if")
            else:
                need(cond, ["pattern", "why"], str, problems, "expectations.json exclusive_if")
                try:
                    re.compile(cond.get("pattern") or "")
                except re.error as error:
                    problems.append("expectations.json exclusive_if: pattern isn't a valid regex: %s" % error)
                    expectations.pop("exclusive_if")
        globs = expectations.get("not_subject", [])
        if not isinstance(globs, list) or not all(isinstance(g, str) and g for g in globs):
            problems.append("expectations.json: not_subject must be a list of globs")
        native = expectations.get("native_tests")
        if native is not None:
            if not isinstance(native, dict) or not isinstance(native.get("argv"), list) or not native["argv"]:
                problems.append("expectations.json: native_tests needs a non-empty argv list")
                expectations.pop("native_tests")
            elif "free_port_env" in native and not isinstance(native["free_port_env"], str):
                problems.append("expectations.json: native_tests.free_port_env must be a variable name")
    cases = load(task_dir, "reference_cases.json", problems) if os.path.isfile(os.path.join(task_dir, "reference_cases.json")) else []
    if not isinstance(cases, list) or not all(isinstance(c, dict) for c in cases):
        problems.append("reference_cases.json must be a list of objects")
        cases = []
    runnable = []
    for c in cases:
        label = "reference_cases.json " + str(c.get("id"))
        before = len(problems)
        need(c, ["id", "why"], str, problems, label)
        if not isinstance(c.get("edits"), list) or not c["edits"]:
            problems.append("%s: edits must be a non-empty list" % label)
        elif not all(isinstance(e, dict) and (set(e) in ({"file", "old", "new"}, {"file", "content"}, {"move", "to"}))
                     for e in c["edits"]):
            problems.append("%s: each edit is {file, old, new}, {file, content} or {move, to}" % label)
        if not isinstance(c.get("fails", []), list):
            problems.append("%s: fails must be a list of hidden test names" % label)
        if "env" in c and not (isinstance(c["env"], dict) and all(isinstance(k, str) and isinstance(v, str)
                                                                  for k, v in c["env"].items())):
            problems.append("%s: env must map variable names to strings" % label)
        if len(problems) == before:
            runnable.append(c)
    if len({c.get("id") for c in cases}) != len(cases):
        problems.append("reference_cases.json has duplicate ids")
    return mutants, expectations or {}, runnable


def matching_files(root, pattern, flags=0):
    """Files under root (not .git or caches) whose text matches the regex, as relative paths."""
    rx = re.compile(pattern, flags)
    found = []
    for folder, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in (".git", "__pycache__")]
        for name in files:
            path = os.path.join(folder, name)
            with open(path, encoding="utf-8", errors="replace") as f:
                if rx.search(f.read()):
                    found.append(os.path.relpath(path, root))
    return found


def apply_case(project, case):
    """Applies a reference case's edits to project; returns the problems (an edit that doesn't apply)."""
    problems = []
    for edit in case["edits"]:
        if "move" in edit:
            source, target = os.path.join(project, edit["move"]), os.path.join(project, edit["to"])
            if not os.path.exists(source):
                problems.append("%s: nothing to move at %s" % (case["id"], edit["move"]))
                continue
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.move(source, target)
            continue
        path = os.path.join(project, edit["file"])
        if "content" in edit:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(edit["content"])
            continue
        text = ""
        if os.path.isfile(path):
            with open(path, encoding="utf-8", newline="") as f:
                text = f.read()
        if text.count(edit["old"]) != 1:
            problems.append("%s: old text found %d times in %s" % (case["id"], text.count(edit["old"]), edit["file"]))
            continue
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(text.replace(edit["old"], edit["new"], 1))
    return problems


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def native_tests_pass(project, native):
    """Runs the fixture's own tests in `project`; True if they pass."""
    argv = [sys.executable if a == "python" else a for a in native["argv"]]
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    if native.get("free_port_env"):
        env[native["free_port_env"]] = str(free_port())
    try:
        done = subprocess.run(argv, cwd=project, env=env, capture_output=True, timeout=120)
    except subprocess.TimeoutExpired:
        return False
    return done.returncode == 0


def verify(task):
    task_dir = os.path.join(HERE, task)
    problems, warnings = [], []
    mutants, expectations, cases = check_files(task_dir, problems, warnings)
    native = expectations.get("native_tests")
    scratch = tempfile.mkdtemp(prefix="obench-verify-")
    try:
        reference = copy_of(os.path.join(task_dir, "reference"), scratch, "reference")
        tests, seconds = check(task_dir, reference)
        print("%s: reference passes %d/%d hidden tests in %.1fs" % (task, len(tests) - len(failing(tests)), len(tests), seconds))
        if failing(tests):
            problems.append("reference fails: " + ", ".join(failing(tests)))
        unknown = sorted(set(expectations.get("timing_tests") or []) - set(tests))
        if unknown:
            problems.append("expectations.json: timing_tests names no hidden test: " + ", ".join(unknown))
        if seconds > 60:
            problems.append("check.py took %.1fs" % seconds)

        fixture = copy_of(os.path.join(task_dir, "fixture"), scratch, "fixture")
        fixture_tests, _ = check(task_dir, fixture)
        print("%s: fixture fails %d/%d: %s" % (task, len(failing(fixture_tests)), len(fixture_tests),
                                               ", ".join(failing(fixture_tests)) or "none"))
        if native and not native_tests_pass(fixture, native):
            problems.append("the fixture's own tests (%s) fail on the fixture" % " ".join(native["argv"]))
            native = None

        cond = expectations.get("exclusive_if")
        if cond:
            for side in ("fixture", "reference"):
                hits = matching_files(os.path.join(task_dir, side), cond["pattern"])
                if hits:
                    problems.append("exclusive_if matches %s/%s, so every scoring would hold port locks"
                                    % (side, ", ".join(hits[:3])))

        for case in cases:
            project = copy_of(os.path.join(task_dir, "reference"), scratch, "case-" + case["id"])
            applied = apply_case(project, case)
            problems += applied
            if not applied:
                broken = failing(check(task_dir, project, case.get("env"))[0])
                expected = sorted(case.get("fails", []))
                print("%s: case %s%s fails %s" % (task, case["id"], " (env %s)" % case["env"] if case.get("env") else "",
                                                 ", ".join(broken) or "nothing"))
                if broken != expected:
                    problems.append("case %s should fail %s, but fails %s (%s)" % (
                        case["id"], ", ".join(expected) or "nothing", ", ".join(broken) or "nothing", case["why"]))
            shutil.rmtree(project, ignore_errors=True)

        caught_by_suite = []
        for mutant in mutants:
            for side in ("fixture", "reference"):
                path = os.path.join(task_dir, side, mutant["file"])
                count = 0
                if os.path.isfile(path):
                    with open(path, encoding="utf-8", newline="") as f:
                        count = f.read().count(mutant["old"])
                if count != 1:
                    problems.append("%s: old text found %d times in %s/%s" % (mutant["id"], count, side, mutant["file"]))
            mutated = copy_of(os.path.join(task_dir, "reference"), scratch, "mutant-" + mutant["id"])
            mutate(mutated, mutant)
            broken = failing(check(task_dir, mutated)[0])
            shutil.rmtree(mutated, ignore_errors=True)
            line = "%s: %s breaks %s" % (task, mutant["id"], ", ".join(broken) or "NOTHING")
            if not broken:
                problems.append("%s makes no hidden test fail" % mutant["id"])
            if native:
                mutated = copy_of(os.path.join(task_dir, "fixture"), scratch, "native-" + mutant["id"])
                mutate(mutated, mutant)
                caught = not native_tests_pass(mutated, native)
                shutil.rmtree(mutated, ignore_errors=True)
                flagged = mutant.get("caught_by_native_tests") is True
                line += "; the fixture's tests %s it" % ("catch" if caught else "miss")
                if caught:
                    caught_by_suite.append(mutant["id"])
                if caught and not flagged:
                    problems.append("%s is caught by the fixture's own tests: replace it, or mark it "
                                    "\"caught_by_native_tests\": true" % mutant["id"])
                if flagged and not caught:
                    problems.append("%s says caught_by_native_tests, but the fixture's tests miss it" % mutant["id"])
            print(line)
        if native:
            print("%s: the fixture's own tests catch %d/%d mutants: %s" % (
                task, len(caught_by_suite), len(mutants), ", ".join(caught_by_suite) or "none"))
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    for warning in warnings:
        print("%s: WARNING: %s" % (task, warning))
    for problem in problems:
        print("%s: PROBLEM: %s" % (task, problem))
    return not problems


def main():
    tasks = sys.argv[1:] or sorted(d for d in os.listdir(HERE) if os.path.isdir(os.path.join(HERE, d, "reference")))
    ok = all([verify(task) for task in tasks])
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
