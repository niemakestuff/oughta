# Three checks: no native test returns early, as passed, on the systems a claim isn't about (it's
# gated with #[cfg] instead); every rig that runs tests only on some systems belongs to an ought
# that names them, or runs other tests on every system and those only where they're built; and the
# shared native-test probe (shared/cargo_test.star) passes on the other systems without running a
# test, and judges the tests on the named ones.

load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "SKIPPED", "TestRun", "judge_tests")

# A call of the shared helper that runs native tests, built from pieces so that this rig, which
# runs none, doesn't read as one that does.
RUNNER = "run_" + "tests("
RIG_RUNNER = "run_rig_" + "tests("

# How the ought of a rig with `only_on = KEY` names its systems.
SYSTEMS = {"windows": "On Windows,", "unix": "On Unix,", "linux": "On Linux,"}

# The systems oughta's CI runs on: those `only_on = KEY` runs tests on, and those a test is built
# on under each #[cfg(...)] it may carry. Under any other #[cfg(...)], a test counts as built on all.
ALL_SYSTEMS = ["linux", "macos", "windows"]
GATES = {"windows": ["windows"], "unix": ["linux", "macos"], "linux": ["linux"]}
CFGS = {
    "#[cfg(windows)]": ["windows"],
    "#[cfg(unix)]": ["linux", "macos"],
    "#[cfg(target_os = \"linux\")]": ["linux"],
    "#[cfg(target_os = \"macos\")]": ["macos"],
    "#[cfg(not(target_os = \"macos\"))]": ["linux", "windows"],
}

NONE_RAN = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.00s\n"

# A host, the systems an ought is about, what cargo test printed, and the verdict it must get.
Sample = record(host = str, only_on = str, output = str, kind = VerdictKind)

SAMPLES = [
    Sample(host = "x86_64-unknown-linux-gnu", only_on = "windows", output = "", kind = Verdict.Pass),
    Sample(host = "aarch64-apple-darwin", only_on = "windows", output = "", kind = Verdict.Pass),
    Sample(host = "aarch64-apple-darwin", only_on = "linux", output = "", kind = Verdict.Pass),
    Sample(host = "x86_64-pc-windows-msvc", only_on = "unix", output = "", kind = Verdict.Pass),
    Sample(host = "x86_64-pc-windows-msvc", only_on = "linux", output = "", kind = Verdict.Pass),
    Sample(host = "x86_64-pc-windows-msvc", only_on = "windows", output = NONE_RAN, kind = Verdict.Fail),
    Sample(host = "aarch64-pc-windows-msvc", only_on = "windows", output = NONE_RAN, kind = Verdict.Fail),
    Sample(host = "aarch64-apple-darwin", only_on = "unix", output = NONE_RAN, kind = Verdict.Fail),
    Sample(host = "x86_64-unknown-linux-musl", only_on = "linux", output = NONE_RAN, kind = Verdict.Fail),
    Sample(host = "x86_64-unknown-linux-gnu", only_on = "unix", output = NONE_RAN, kind = Verdict.Fail),
    Sample(host = "", only_on = "windows", output = NONE_RAN, kind = Verdict.Fail),
]

def listed(ctx: Context, paths: list[str]) -> list[str] | str:
    """The files git lists under `paths`, untracked ones too, or why it couldn't tell."""
    out = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--"] + paths)
    if not out.is_ok:
        return out.error.message
    if out.value.exit_code != 0:
        return "git ls-files failed: " + out.value.standard_error.strip()
    return out.value.standard_output.splitlines()

def is_test(lines: list[str], n: int) -> bool:
    """Whether the function on line `n` has a `#[test]` attribute."""
    for back in range(n - 1, -1, -1):
        above = lines[back].strip()
        if above == "#[test]":
            return True
        if not (above.startswith("#[") or above.startswith("//")):
            return False
    return False

def early_returns(path: str, text: str) -> list[str]:
    """Each `if` on cfg!(...) or std::env::consts::OS in test code whose block returns before any
    assert, each `#[cfg(...)]` on a return statement, and each function in test code whose body
    starts with a `#[cfg(...)]` block: a test that passes having checked nothing on the systems it
    skips. In src/, test code follows `#[cfg(test)]`; tests/ and .oughta/ (rig
    folders and shared helpers) hold only test code."""
    lines = text.replace("\r\n", "\n").split("\n")
    testing = path.startswith("tests/") or path.startswith(".oughta/")
    found = []
    for n in range(len(lines)):
        line = lines[n].strip()
        if line == "#[cfg(test)]":
            testing = True
        if testing and line.startswith("fn ") and line.endswith("{") and is_test(lines, n):
            body =[b.strip() for b in lines[n + 1:n + 40] if b.strip() != "" and not b.strip().startswith("//")]
            if len(body) >= 2 and body[0].startswith("#[cfg(") and body[1] == "{":
                found.append("%s:%d" % (path, n + 1))
            continue
        if not testing:
            continue
        if line.startswith("#[cfg(") and next_returns(lines[n + 1:]):
            found.append("%s:%d" % (path, n + 1))
        elif line.startswith("if ") and ("cfg!(" in line or "consts::OS" in line) and block_returns(lines[n:]):
            found.append("%s:%d" % (path, n + 1))
    return found

def statements(line: str) -> list[str]:
    """The statements on a line, roughly: its pieces between semicolons, stripped."""
    return [s.strip() for s in line.split(";") if s.strip() != ""]

def passes(statement: str) -> bool:
    """Whether a statement returns from a test as passed: `return` or `return Ok(())`. A helper
    returning a value isn't a test passing."""
    return statement == "return" or statement.replace(" ", "").startswith("returnOk(())")

def next_returns(lines: list[str]) -> bool:
    """Whether the first line of code in `lines` returns as passed."""
    for line in lines:
        line = line.strip()
        if line == "" or line.startswith("//"):
            continue
        return len(statements(line)) > 0 and passes(statements(line)[0])
    return False

def block_returns(lines: list[str]) -> bool:
    """Whether the block the `if` on the first of `lines` opens returns as passed before any assert
    and without saying it skipped (a skip reads Unknown, not passed)."""
    depth = 0
    for line in lines:
        line = line.strip()
        if depth == 0:
            if "{" not in line:
                continue
            line = line[line.find("{") + 1:]
            depth = 1
        if line.startswith("//"):
            continue
        if SKIPPED in line:
            return False
        for statement in statements(line):
            if statement.startswith("assert"):
                return False
            if passes(statement):
                return True
        depth += line.count("{") - line.count("}")
        if depth <= 0:
            return False
    return False

def intent_of(spec: dict[str, str], name: str) -> str | None:
    """The text after `name:` in the spec, up to the next blank line, on one line."""
    for text in spec.values():
        text = text.replace("\r\n", "\n")
        for start in ["\n%s:\n" % name, "\n  %s:\n" % name, "\n    %s:\n" % name]:
            at = ("\n" + text).find(start)
            if at >= 0:
                rest = ("\n" + text)[at + len(start):]
                end = rest.find("\n\n")
                return " ".join((rest if end < 0 else rest[:end]).split())
    return None

def named_tests(call: str) -> list[str]:
    """The test names a call on one line passes: its strings but the values of only_on and
    unit_module."""
    pieces = call.split("\"")
    names = []
    for i in range(1, len(pieces), 2):
        before = pieces[i - 1].rstrip()
        if not before.endswith("only_on =") and not before.endswith("unit_module ="):
            names.append(pieces[i])
    return names

def built_on(folder: str, test: str) -> list[str]:
    """The systems where `test`, a test of a rig folder's test.rs and unit.rs, is built: all
    unless each of its definitions has a #[cfg(...)] of CFGS above it."""
    systems = []
    lines = folder.replace("\r\n", "\n").split("\n")
    for n in range(len(lines)):
        if not lines[n].startswith("fn %s(" % test):
            continue
        here = ALL_SYSTEMS
        for back in range(n - 1, -1, -1):
            above = lines[back].strip()
            if not (above.startswith("#[") or above.startswith("//")):
                break
            if above in CFGS:
                here = CFGS[above]
        systems += [s for s in here if s not in systems]
    return systems if systems else ALL_SYSTEMS

def built_only_where_run(calls: list[str], gated: list[str], folder: str) -> bool:
    """Whether the rig also runs tests on every system, and each test a `gated` call names is
    built only on systems where the rig's calls run it: running it nowhere else checks no less."""
    if not [call for call in calls if "only_on = " not in call]:
        return False
    for call in gated:
        names = named_tests(call)
        if not names:
            return False
        for test in names:
            run_on = []
            for other in calls:
                if test in named_tests(other):
                    for key in GATES.keys():
                        if "only_on = \"%s\"" % key in other:
                            run_on += GATES[key]
            if [s for s in built_on(folder, test) if s not in run_on]:
                return False
    return True

def judge_samples(samples: list[Sample]) -> list[str]:
    wrong = []
    for s in samples:
        got = judge_tests(TestRun(exit_code = 0, output = s.output, expected = 1, host = s.host, only_on = s.only_on))
        if got.kind != s.kind:
            wrong.append("only_on %s on %s: %s, not %s" % (s.only_on, s.host, got.kind, s.kind))
    return wrong

def judge(tests: dict[str, str], rigs: dict[str, str], spec: dict[str, str]) -> Verdict:
    wrong = []
    for path in sorted(tests.keys()):
        for at in early_returns(path, tests[path]):
            wrong.append("%s: a test returns early on some systems; gate it with #[cfg(...)]" % at)
    for name in sorted(rigs.keys()):
        calls = [line for line in rigs[name].splitlines() if RUNNER in line or RIG_RUNNER in line]
        folder = tests.get(".oughta/rigs/%s/test.rs" % name, "") + "\n" + tests.get(".oughta/rigs/%s/unit.rs" % name, "")
        for key in sorted(SYSTEMS.keys()):
            gated = [line for line in calls if "only_on = \"%s\"" % key in line]
            if not gated:
                continue
            intent = intent_of(spec, name)
            if intent == None:
                wrong.append("%s: no ought of that name in the spec" % name)
            elif SYSTEMS[key] not in intent and not built_only_where_run(calls, gated, folder):
                wrong.append("%s runs tests only with only_on = \"%s\", but its ought doesn't say \"%s\", and they aren't tests built only there next to ones it runs on every system" % (name, key, SYSTEMS[key]))
    wrong += judge_samples(SAMPLES)
    if wrong:
        return Verdict.Fail("\n".join(wrong))
    return Verdict.Pass

def read_all(ctx: Context, paths: list[str], suffix: str) -> dict[str, str] | str:
    files = listed(ctx, paths)
    if type(files) == "string":
        return files
    out = {}
    for path in files:
        if not path.endswith(suffix):
            continue
        text = ctx.read_file(path)
        if text.is_ok:
            out[path] = text.value
        elif text.error.kind != "NotFound":
            return "could not read %s: %s" % (path, text.error.message)
    return out

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE + [".oughta/rigs", ".oughta/shared"])

def probe(ctx: ProbeContext) -> Verdict:
    tests = read_all(ctx, ["src", "tests", ".oughta/rigs", ".oughta/shared"], ".rs")
    rig_files = read_all(ctx, [".oughta/rigs"], "/rig.star")
    spec = read_all(ctx, ["oughts"], ".yaml")
    for found in [tests, rig_files, spec]:
        if type(found) == "string":
            return Verdict.Unknown(found)
    rigs = {}
    for path, text in rig_files.items():
        rigs[path[len(".oughta/rigs/"):len(path) - len("/rig.star")]] = text
    return judge(tests, rigs, spec)

Case = record(tests = dict[str, str], rigs = dict[str, str], spec = dict[str, str])

GATED = "#[cfg(windows)]\n#[test]\nfn pathext() {\n    assert!(true);\n}\n"
EARLY = "#[test]\nfn pathext() {\n    if !cfg!(windows) {\n        return; // Windows only.\n    }\n    assert!(true);\n}\n"
SPEC = "intent: t\n\npathext:\n  intent: >\n    On Windows, PATHEXT\n    applies.\n  checked: always\n"
RIG = "    return " + RUNNER + "ctx, [\"pathext\"], only_on = \"windows\")\n"
# Tests built on every system and only on some, rigs that run both, and an ought about every system.
EVERYWHERE = "#[test]\nfn everywhere() {\n    assert!(true);\n}\n"
NOT_MACOS = "#[cfg(not(target_os = \"macos\"))]\n#[test]\nfn pathext() {\n    assert!(true);\n}\n"
BOTH = "    " + RIG_RUNNER + "ctx, [\"everywhere\"])\n    return " + RIG_RUNNER + "ctx, [\"pathext\"], only_on = \"windows\")\n"
LINUX = "    return " + RIG_RUNNER + "ctx, [\"pathext\"], only_on = \"linux\")\n"
ANY = SPEC.replace("On Windows, ", "")

def drill(param: Case) -> Verdict:
    return judge(param.tests, param.rigs, param.spec)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (Case(tests = {"tests/a.rs": GATED}, rigs = {"pathext": RIG}, spec = {"oughts/t.yaml": SPEC}), Verdict.Pass),
            (Case(tests = {"src/a.rs": "fn f() {\n    if cfg!(windows) {\n        return;\n    }\n}\n" + "#[cfg(test)]\nmod tests {\n" + GATED + "}\n"}, rigs = {}, spec = {}), Verdict.Pass),
            (Case(tests = {"tests/a.rs": EARLY}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"src/a.rs": "#[cfg(test)]\nmod tests {\n" + EARLY + "}\n"}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"tests/a.rs": "#[test]\nfn f() {\n    if cfg!(unix) { return; }\n}\n"}, rigs = {}, spec = {}), Verdict.Fail),
            # Other shapes of an early return: a print first, a returned value, the system by
            # name, a gated return statement.
            (Case(tests = {"tests/a.rs": EARLY.replace("        return;", "        eprintln!(\"Windows only\");\n        return;")}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"tests/a.rs": "#[test]\nfn f() -> std::io::Result<()> {\n    if cfg!(unix) { return Ok(()); }\n    Ok(())\n}\n"}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"tests/a.rs": EARLY.replace("!cfg!(windows)", "std::env::consts::OS != \"windows\"")}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"tests/a.rs": "#[test]\nfn f() {\n    #[cfg(not(windows))]\n    return;\n    assert!(true);\n}\n"}, rigs = {}, spec = {}), Verdict.Fail),
            # A cfg!(...) branch that asserts before it returns checks something.
            (Case(tests = {"tests/a.rs": "#[test]\nfn f() {\n    if cfg!(windows) {\n        assert!(true);\n        return;\n    }\n    assert!(true);\n}\n"}, rigs = {}, spec = {}), Verdict.Pass),
            # A test that says it skipped reads Unknown, not passed; a helper returns a value.
            (Case(tests = {"tests/a.rs": EARLY.replace("        return;", "        println!(\"Windows only" + SKIPPED + "\");\n        return;")}, rigs = {}, spec = {}), Verdict.Pass),
            (Case(tests = {"tests/a.rs": "fn bash() -> Option<String> {\n    if cfg!(windows) {\n        return None;\n    }\n    Some(String::new())\n}\n"}, rigs = {}, spec = {}), Verdict.Pass),
            (Case(tests = {"tests/a.rs": "#[test]\nfn f() {\n    // Linux only.\n    #[cfg(target_os = \"linux\")]\n    {\n        assert!(true);\n    }\n}\n"}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {"tests/a.rs": "fn link() -> bool {\n    #[cfg(windows)]\n    {\n        true\n    }\n    #[cfg(unix)]\n    {\n        false\n    }\n}\n"}, rigs = {}, spec = {}), Verdict.Pass),
            (Case(tests = {}, rigs = {"pathext": RIG}, spec = {"oughts/t.yaml": SPEC.replace("On Windows, ", "")}), Verdict.Fail),
            (Case(tests = {}, rigs = {"pathext": RIG.replace("windows", "linux")}, spec = {"oughts/t.yaml": SPEC}), Verdict.Fail),
            (Case(tests = {}, rigs = {"other": RIG}, spec = {"oughts/t.yaml": SPEC}), Verdict.Fail),
            # Tests in a rig folder, and rigs that run them.
            (Case(tests = {".oughta/rigs/pathext/test.rs": EARLY}, rigs = {}, spec = {}), Verdict.Fail),
            (Case(tests = {}, rigs = {"pathext": RIG.replace(RUNNER, RIG_RUNNER)}, spec = {"oughts/t.yaml": SPEC.replace("On Windows, ", "")}), Verdict.Fail),
            # A rig that runs some tests on every system, and others only where they're built.
            (Case(tests = {".oughta/rigs/pathext/test.rs": EVERYWHERE + GATED}, rigs = {"pathext": BOTH}, spec = {"oughts/t.yaml": ANY}), Verdict.Pass),
            (Case(tests = {".oughta/rigs/pathext/test.rs": EVERYWHERE + GATED.replace("#[cfg(windows)]\n", "")}, rigs = {"pathext": BOTH}, spec = {"oughts/t.yaml": ANY}), Verdict.Fail),
            (Case(tests = {".oughta/rigs/pathext/test.rs": EVERYWHERE + GATED.replace("windows", "unix")}, rigs = {"pathext": BOTH}, spec = {"oughts/t.yaml": ANY}), Verdict.Fail),
            (Case(tests = {".oughta/rigs/pathext/test.rs": GATED}, rigs = {"pathext": RIG.replace(RUNNER, RIG_RUNNER)}, spec = {"oughts/t.yaml": ANY}), Verdict.Fail),
            (Case(tests = {".oughta/rigs/pathext/test.rs": EVERYWHERE + NOT_MACOS}, rigs = {"pathext": BOTH + LINUX}, spec = {"oughts/t.yaml": ANY}), Verdict.Pass),
            (Case(tests = {".oughta/rigs/pathext/test.rs": EVERYWHERE + NOT_MACOS}, rigs = {"pathext": BOTH}, spec = {"oughts/t.yaml": ANY}), Verdict.Fail),
        ])
    )
