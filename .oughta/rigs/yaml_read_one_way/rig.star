# The spec, the lock and audit logs are read by one YAML reader. The structure is checked here:
# only src/fsutil.rs calls the YAML parser, spec.rs, lock.rs and audit.rs read through its
# from_yaml, and the words for a file as a whole (several documents, too deep, too large) are
# written only there. The native test shows the three files report them the same way.

load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "run_tests")

READER = "src/fsutil.rs"
READERS = ["src/spec.rs", "src/lock.rs", "src/audit.rs"]
READ_CALL = "fsutil::from_yaml"

# Built from pieces so this file doesn't match itself.
PARSER_CALLS = ["serde_saphyr::" + "from_", "from_str_" + "with_options", "serde_" + "yaml::"]
WORDS = ["holds one YAML " + "document; this one has several", "levels " + "deep\"", "too large " + "to read\""]

def judge(files: dict[str, str]) -> Verdict:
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
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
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
    verdict = judge(files)
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_tests(ctx, ["--test", "spec_behaviors", "--", "--exact", "yaml_read_one_way"])

def drill(param: dict[str, str]) -> Verdict:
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

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # The lock parsed on its own.
            (with_file(GOOD, "src/lock.rs", "let raw: RawLock = serde_saphyr::from_str_with_options(text, options)\n"), Verdict.Fail),
            # A fourth file parsing YAML.
            (with_file(GOOD, "src/state.rs", "serde_saphyr::from_str(text)\n"), Verdict.Fail),
            # The spec wording a second document its own way.
            (with_file(GOOD, "src/spec.rs", GOOD["src/spec.rs"] + "\"a spec file holds one YAML document; this one has several\"\n"), Verdict.Fail),
            # The reader without the words for a file too deep.
            (with_file(GOOD, "src/fsutil.rs", GOOD["src/fsutil.rs"].replace("levels deep\"", "deep\"")), Verdict.Fail),
            # An audit log read some other way.
            (with_file(GOOD, "src/audit.rs", "let log: Log = read(text)\n"), Verdict.Fail),
            (without(GOOD, "src/fsutil.rs"), Verdict.Fail),
        ])
    )
