# The spec, the lock and audit logs are read by one YAML reader. The structure is checked in the
# source: only src/fsutil.rs calls the YAML parser, spec.rs, lock.rs and audit.rs read through
# its from_yaml, and the words for a file as a whole (several documents, too deep, too large) are
# written only there. The behavior is checked on throwaway projects: `oughta status` on each kind
# of file with a second document, too deep, too large, a boolean that isn't true or false, or a
# key twice, and on a valid one.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

READER = "src/fsutil.rs"
READERS = ["src/spec.rs", "src/lock.rs", "src/audit.rs"]
READ_CALL = "fsutil::from_yaml"

# Built from pieces so this file doesn't match itself.
PARSER_CALLS = ["serde_saphyr::" + "from_", "from_str_" + "with_options", "serde_" + "yaml::"]
WORDS = ["holds one YAML " + "document; this one has several", "levels " + "deep\"", "too large " + "to read\""]

def judge_source(files: dict[str, str]) -> list[str]:
    problems = []
    for path in sorted(files.keys()):
        text = files[path]
        if path == READER:
            continue
        for call in PARSER_CALLS:
            if call in text:
                problems.append("%s parses YAML itself (%s): read it with %s" % (path, call, READ_CALL))
        for words in WORDS:
            if words in text:
                problems.append("%s words a YAML file problem itself (%s)" % (path, words))
    reader = files.get(READER)
    if reader == None:
        problems.append("%s is missing" % READER)
    else:
        for words in WORDS:
            if words not in reader:
                problems.append("%s doesn't word: %s" % (READER, words))
    for path in READERS:
        if READ_CALL not in files.get(path, ""):
            problems.append("%s doesn't read its YAML with %s" % (path, READ_CALL))
    return problems

# The behavior. Each case is a fresh project with one file written, and what `oughta status`
# must do: "valid" (exit 0), "refused" (exit 2, the error naming the file), or "at_line": exit 2
# with the one-line error `before` LINE `after`.
Case = record(name = str, path = str, text = str, outcome = str, before = field(str, ""), after = field(str, ""))

SPEC = "oughts/a.yaml"
LOCK = ".oughta/oughta.lock"
AUDIT = ".oughta/audits/20261217T084700Z-k3f9.yaml"
SEVERAL = "holds one YAML document; this one has several"
LOCK_FIX = "It's written only by oughta: restore it from version control, then run `oughta lock`"
AUDIT_FIX = "Fix it; `oughta help audit` lists the fields"
DEEP = "[" * 70 + "]" * 70
LOG = "kind: formal\nscope: [billing]\ninitiated_by: ci\nagent: { model: m, harness: h }\nstarted_at: 2026-12-17T08:47:00Z\nended_at: 2026-12-17T09:12:41Z\nfinished: true\ncommit: null\nenvironment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }\nsummary: s\nfindings: []\n"

# The parser's own words for its errors, which must never show.
PARSER_WORDS = ["limits", "breach", "budget", "multiple found", "Depth"]

def large(key: str) -> str:
    """A map of three-field maps under `key`, with far more aliases than anchors, as in a file
    built to expand: 149 aliases of one anchor."""
    text = key + ":\n  o0: { intent_hash: &a a, when_hash: *a, rig_hash: *a }\n"
    for n in range(1, 50):
        text += "  o%d: { intent_hash: *a, when_hash: *a, rig_hash: *a }\n" % n
    return text

CASES = [
    Case(name = "spec_valid", path = SPEC, text = "intent: a\nwhen: always\nwip: false\n", outcome = "valid"),
    Case(name = "spec_several", path = SPEC, text = "intent: a\nwhen: always\n---\nintent: b\n", outcome = "at_line", before = "E0301: oughts/a.yaml:", after = ": a spec file " + SEVERAL),
    Case(name = "spec_deep", path = SPEC, text = "intent: a\nwhen: always\nnotes: " + DEEP + "\n", outcome = "at_line", before = "E0301: oughts/a.yaml:", after = ": nested more than 64 levels deep; flatten it, or move child oughts into a directory of their own"),
    Case(name = "spec_large", path = SPEC, text = "intent: a\nwhen: always\n" + large("notes"), outcome = "at_line", before = "E0301: oughts/a.yaml:", after = ": too large to read; split it into smaller files"),
    Case(name = "spec_boolean", path = SPEC, text = "intent: a\nwhen: always\nwip: yes\n", outcome = "refused"),
    Case(name = "spec_key_twice", path = SPEC, text = "intent: a\nintent: b\nwhen: always\n", outcome = "refused"),
    Case(name = "lock_valid", path = LOCK, text = "version: 1\noughts: {}\n", outcome = "valid"),
    Case(name = "lock_several", path = LOCK, text = "version: 1\noughts: {}\n---\nversion: 1\n", outcome = "at_line", before = "E0502: .oughta/oughta.lock is damaged: line ", after = ": the lock %s. %s" % (SEVERAL, LOCK_FIX)),
    Case(name = "lock_large", path = LOCK, text = "version: 1\n" + large("oughts"), outcome = "at_line", before = "E0502: .oughta/oughta.lock is damaged: line ", after = ": too large to read. " + LOCK_FIX),
    # Nothing in a lock nests deep: a deep value is the wrong type before it's too deep.
    Case(name = "lock_deep", path = LOCK, text = "version: 1\noughts:\n  one: " + DEEP + "\n", outcome = "refused"),
    Case(name = "lock_key_twice", path = LOCK, text = "version: 1\nversion: 1\noughts: {}\n", outcome = "refused"),
    Case(name = "audit_valid", path = AUDIT, text = LOG + "oughts: {}\n", outcome = "valid"),
    Case(name = "audit_several", path = AUDIT, text = LOG + "oughts: {}\n---\n" + LOG + "oughts: {}\n", outcome = "at_line", before = "E0601: %s:" % AUDIT, after = ": not a valid audit log: an audit log %s. %s" % (SEVERAL, AUDIT_FIX)),
    Case(name = "audit_large", path = AUDIT, text = LOG + large("oughts"), outcome = "at_line", before = "E0601: %s:" % AUDIT, after = ": not a valid audit log: too large to read. " + AUDIT_FIX),
    Case(name = "audit_deep", path = AUDIT, text = LOG + "oughts: {}\nnotes: " + DEEP + "\n", outcome = "refused"),
    Case(name = "audit_boolean", path = AUDIT, text = LOG.replace("finished: true", "finished: yes") + "oughts: {}\n", outcome = "refused"),
    Case(name = "audit_key_twice", path = AUDIT, text = LOG + "oughts: {}\nsummary: t\n", outcome = "refused"),
]

# What `oughta status` did in a case.
Seen = record(name = str, exit_code = int, stderr = str)

def problem(case: Case, seen: Seen) -> str | None:
    err = seen.stderr.strip()
    if case.outcome == "valid":
        if seen.exit_code != 0:
            return "%s: valid, but status exited %d: %s" % (case.name, seen.exit_code, err)
        return None
    if seen.exit_code != 2 or len(err.splitlines()) != 1:
        return "%s: status exited %d, not 2 with one line: %s" % (case.name, seen.exit_code, err)
    for word in PARSER_WORDS:
        if word in err:
            return "%s: in the parser's own words (%s): %s" % (case.name, word, err)
    if case.path not in err:
        return "%s: the error doesn't name %s: %s" % (case.name, case.path, err)
    if case.outcome == "at_line":
        line = ""
        if err.startswith(case.before) and err.endswith(case.after):
            line = err[len(case.before):len(err) - len(case.after)]
        if not line.isdigit():
            return "%s: `%s`, not `%sLINE%s`" % (case.name, err, case.before, case.after)
    return None

def judge_behavior(seen: list[Seen]) -> list[str]:
    problems = []
    by_name = {s.name: s for s in seen}
    for case in CASES:
        s = by_name.get(case.name)
        if s == None:
            problems.append("%s: not read" % case.name)
            continue
        found = problem(case, s)
        if found != None:
            problems.append(found)
    return problems

Reading = record(files = dict[str, str], seen = list[Seen])

def judge(reading: Reading) -> Verdict:
    problems = judge_source(reading.files) + judge_behavior(reading.seen)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def source(ctx: Context) -> dict[str, str] | Verdict:
    listed = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", "src"])
    if not listed.is_ok:
        return Verdict.Unknown("could not run git: %s" % listed.error.message)
    if listed.value.exit_code != 0:
        return Verdict.Unknown("git ls-files exited %d: %s" % (listed.value.exit_code, listed.value.standard_error.strip()))
    files = {}
    for path in listed.value.standard_output.splitlines():
        if not path.endswith(".rs"):
            continue
        text = ctx.read_file(path)
        if text.is_ok:
            files[path] = text.value
    return files

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    files = source(ctx)
    if type(files) != "dict":
        return files
    bin = oughta(CARGO_TARGET_DIR)
    steps = []
    for case in CASES:
        steps += run([bin, "init", "--agents-md", "no", "--ci-setup", "none"], folder = case.name)
        steps += write(case.name + "/" + case.path, case.text)
        steps += run([bin, "status"], folder = case.name)
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    seen = []
    for n in range(len(CASES)):
        init = done[2 * n]
        status = done[2 * n + 1]
        if init["exit_code"] != 0:
            return Verdict.Fail("oughta init failed: %s" % init["stderr"])
        if status["exit_code"] == None:
            return Verdict.Fail("%s: oughta status didn't end within 60 seconds" % CASES[n].name)
        seen.append(Seen(name = CASES[n].name, exit_code = status["exit_code"], stderr = status["stderr"]))
    return judge(Reading(files = files, seen = seen))

def drill(param: Reading) -> Verdict:
    return judge(param)

GOOD = {
    "src/fsutil.rs": "pub fn from_yaml<T>(text: &str) {\n    serde_saphyr::from_str_with_options(text, options)\n}\n\"{file} holds one YAML document; this one has several\"\n\"nested more than {levels} levels deep\"\n\"too large to read\"\n",
    "src/spec.rs": "crate::fsutil::from_yaml::<RawNode>(text)\nformat!(\"{message}; split it into smaller files\")\n",
    "src/lock.rs": "let raw: RawLock = crate::fsutil::from_yaml(text)\n",
    "src/audit.rs": "let log: Log = crate::fsutil::from_yaml(text)\n",
    "src/main.rs": "fn main() {}\n",
}

def without(files: dict[str, str], path: str) -> dict[str, str]:
    return {p: t for p, t in files.items() if p != path}

def with_file(files: dict[str, str], path: str, text: str) -> dict[str, str]:
    out = dict(files)
    out[path] = text
    return out

def good_seen() -> list[Seen]:
    seen = []
    for case in CASES:
        if case.outcome == "valid":
            seen.append(Seen(name = case.name, exit_code = 0, stderr = ""))
        elif case.outcome == "at_line":
            seen.append(Seen(name = case.name, exit_code = 2, stderr = case.before + "4" + case.after + "\n"))
        else:
            seen.append(Seen(name = case.name, exit_code = 2, stderr = "E0601: %s:12: not a valid audit log: `x`: invalid\n" % case.path))
    return seen

def seen_with(name: str, exit_code: int, stderr: str) -> list[Seen]:
    return [Seen(name = name, exit_code = exit_code, stderr = stderr) if s.name == name else s for s in good_seen()]

def files_case(files: dict[str, str]) -> Reading:
    return Reading(files = files, seen = good_seen())

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (files_case(GOOD), Verdict.Pass),
            # The lock parsed on its own.
            (files_case(with_file(GOOD, "src/lock.rs", "let raw: RawLock = serde_saphyr::from_str_with_options(text, options)\n")), Verdict.Fail),
            # A fourth file parsing YAML.
            (files_case(with_file(GOOD, "src/state.rs", "serde_saphyr::from_str(text)\n")), Verdict.Fail),
            # The spec wording a second document its own way.
            (files_case(with_file(GOOD, "src/spec.rs", GOOD["src/spec.rs"] + "\"a spec file holds one YAML document; this one has several\"\n")), Verdict.Fail),
            # The reader without the words for a file too deep.
            (files_case(with_file(GOOD, "src/fsutil.rs", GOOD["src/fsutil.rs"].replace("levels deep\"", "deep\""))), Verdict.Fail),
            # An audit log read some other way.
            (files_case(with_file(GOOD, "src/audit.rs", "let log: Log = read(text)\n")), Verdict.Fail),
            (files_case(without(GOOD, "src/fsutil.rs")), Verdict.Fail),
            # A second document in the lock, in the parser's words.
            (Reading(files = GOOD, seen = seen_with("lock_several", 2, "E0502: .oughta/oughta.lock is damaged: line 3: multiple found. " + LOCK_FIX)), Verdict.Fail),
            # A spec too large, worded without the advice.
            (Reading(files = GOOD, seen = seen_with("spec_large", 2, "E0301: oughts/a.yaml:4: too large to read")), Verdict.Fail),
            # `yes` taken as a boolean in an audit log.
            (Reading(files = GOOD, seen = seen_with("audit_boolean", 0, "")), Verdict.Fail),
            # A key twice in the lock, the last one kept.
            (Reading(files = GOOD, seen = seen_with("lock_key_twice", 0, "")), Verdict.Fail),
            # A valid spec refused.
            (Reading(files = GOOD, seen = seen_with("spec_valid", 2, "E0301: oughts/a.yaml:1: invalid")), Verdict.Fail),
            # No line in the error.
            (Reading(files = GOOD, seen = seen_with("audit_several", 2, "E0601: %s:: not a valid audit log: an audit log %s. %s" % (AUDIT, SEVERAL, AUDIT_FIX))), Verdict.Fail),
            (Reading(files = GOOD, seen = good_seen()[1:]), Verdict.Fail),
        ])
    )
