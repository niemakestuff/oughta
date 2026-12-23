# Every rig's check is inside the hashing boundary. A rig may run native tests that live in its
# own folder (shared:cargo_test.star's run_rig_tests): test.rs, wired into the `rigs` test target
# by tests/rigs.rs, and unit.rs, declared as a module of a src/ module. A rig that passes or fails
# on a native test in tests/ or src/ (outside the boundary) fails this ought, whether it runs the
# test itself or through a file it loads from .oughta/shared/ or another rig, unless its ought is
# about those tests and listed in ABOUT_THE_SUITE.

load("shared:changed.star", "changed")

WIRING = "tests/rigs.rs"

# The oughts about the native test suite itself, whose rigs may run tests from tests/ or src/.
# Adding one changes this rig, so it's reviewed and locked like any other change.
ABOUT_THE_SUITE = []

# The shared file that defines the test runners: its own code runs the tests a rig names, so only
# a call to its run_tests counts, where it's made.
RUNNERS = "cargo_test.star"

# Built from pieces so this file doesn't match itself. A rig that only loads the shared helper to
# test its judging (native_test_probes_run_every_named_test) runs no test. Matched in the text with
# its whitespace removed and single quotes as double, so spacing and line breaks don't matter.
RUNNING = ["run_" + "tests(", "\"cargo\"," + "\"test\"", "\"cargo\"," + "\"nextest\""]
RIG_TEST_RUNNER = "run_rig_" + "tests(ctx"

# What the judge reads: each rig's rig.star by name, the files that wire rig folders' tests in
# (tests/rigs.rs, and src/ files) by path, the .star files in .oughta/shared/ by their path there,
# and ABOUT_THE_SUITE.
Inputs = record(rigs = dict[str, str], files = dict[str, str], shared = field(dict[str, str], {}), about_the_suite = field(list[str], []))

def runs_native_tests(text: str) -> bool:
    code = []
    for line in text.splitlines():
        if not line.strip().startswith("#"):
            code.append(line)
    flat = "".join("\n".join(code).split()).replace("'", "\"")
    for running in RUNNING:
        if running in flat:
            return True
    return False

def loads(text: str, folder: str) -> list[str]:
    """What a file's load statements name: `shared:PATH` and `rig:NAME`; a shared file's plain
    PATH is relative to its folder `folder`."""
    found = []
    for piece in text.split("load(")[1:]:
        quoted = piece.lstrip()
        if not quoted.startswith("\"") and not quoted.startswith("'"):
            continue
        target = quoted[1:].split(quoted[0])[0]
        if ":" not in target:
            target = "shared:" + folder + target
        found.append(target)
    return found

def runners(inputs: Inputs) -> list[str]:
    """The rigs that run native tests themselves or through what they load, by name."""
    files = {}
    for name in inputs.rigs:
        files["rig:" + name] = (inputs.rigs[name], "")
    for path in inputs.shared:
        folder = path.rpartition("/")[0]
        files["shared:" + path] = (inputs.shared[path], folder + "/" if folder != "" else "")
    running = {}
    edges = {}
    for key in files:
        text, folder = files[key]
        running[key] = runs_native_tests(text) and key != "shared:" + RUNNERS
        edges[key] = loads(text, folder)
    # Through loads, as many steps as there are files.
    for _ in files:
        for key in files:
            for target in edges[key]:
                if running.get(target, False):
                    running[key] = True
    return sorted([name for name in inputs.rigs if running["rig:" + name]])

def unit_module(text: str) -> str:
    """The src/ module whose unit tests a run_rig_tests call names, or ""."""
    if "unit_tests = [" not in text or "unit_module = \"" not in text:
        return ""
    return text.split("unit_module = \"")[1].split("\"")[0]

def unit_sources(module: str) -> list[str]:
    path = "src/" + module.replace("::", "/")
    return [path + ".rs", path + "/mod.rs"]

def names_test_rs(text: str) -> bool:
    """Whether a run_rig_tests call names tests from the rig's test.rs."""
    for call in text.split(RIG_TEST_RUNNER)[1:]:
        if call.startswith(", [") or ", tests = [" in call.split("\n")[0]:
            return True
    return False

def wiring_problems(name: str, text: str, files: dict[str, str]) -> list[str]:
    """What's missing for the tests a rig's run_rig_tests call names to come from its own folder."""
    problems = []
    if names_test_rs(text):
        wire = "#[path = \"../.oughta/rigs/%s/test.rs\"]\nmod %s;\n" % (name, name)
        if wire not in files.get(WIRING, ""):
            problems.append("%s: %s doesn't wire in .oughta/rigs/%s/test.rs as module %s" % (name, WIRING, name, name))
    module = unit_module(text)
    if module != "":
        declared = "/.oughta/rigs/%s/unit.rs\"]\nmod %s;\n" % (name, name)
        found = False
        for path in unit_sources(module):
            if declared in files.get(path, ""):
                found = True
        if not found:
            problems.append("%s: src/ module %s doesn't declare .oughta/rigs/%s/unit.rs as module %s" % (name, module, name, name))
    return problems

def judge(inputs: Inputs) -> Verdict:
    offenders = [name for name in runners(inputs) if name not in inputs.about_the_suite]
    unwired = []
    for name in sorted(inputs.rigs.keys()):
        text = inputs.rigs[name]
        if RIG_TEST_RUNNER in text:
            unwired += wiring_problems(name, text, inputs.files)
    problems = []
    if offenders:
        problems.append("these rigs check a behavior by running a native test, outside the boundary: %s" % ", ".join(offenders))
    problems += unwired
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, [".oughta/rigs", ".oughta/shared", WIRING, "src"])

def probe(ctx: ProbeContext) -> Verdict:
    listing = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", ".oughta/rigs", ".oughta/shared"])
    if not listing.is_ok or listing.value.exit_code != 0:
        return Verdict.Unknown("could not list the rigs with git")
    rigs = {}
    shared = {}
    for path in listing.value.standard_output.splitlines():
        parts = path.split("/")
        is_rig = len(parts) == 4 and parts[1] == "rigs" and parts[3] == "rig.star"
        is_shared = parts[1] == "shared" and path.endswith(".star")
        if not is_rig and not is_shared:
            continue
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Unknown(text.error.message)
        if is_rig:
            rigs[parts[2]] = text.value
        else:
            shared["/".join(parts[2:])] = text.value
    if len(rigs) == 0:
        return Verdict.Unknown("git listed no rigs")
    wanted = [WIRING]
    for text in rigs.values():
        module = unit_module(text)
        if module != "":
            wanted += unit_sources(module)
    files = {}
    for path in wanted:
        read = ctx.read_file(path)
        if read.is_ok:
            files[path] = read.value
    return judge(Inputs(rigs = rigs, files = files, shared = shared, about_the_suite = ABOUT_THE_SUITE))

def drill(ctx: ProbeContext, param: Inputs) -> Verdict:
    return judge(param)

def main() -> Rig:
    wrapper = "    return " + RUNNING[0] + "ctx, [\"g01_\"])"
    command = "ctx.run_command([" + RUNNING[1].replace(",", ", ") + ", \"x\"])"
    loads_only = "load(\"shared:cargo_test.star\", \"judge_tests\")"
    starlark = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass"
    own = "    return " + RIG_TEST_RUNNER + ", [\"own\"])\n"
    unit = "    return " + RIG_TEST_RUNNER + ", unit_tests = [\"unit\"], unit_module = \"rig::types\")\n"
    wired = {WIRING: "#[path = \"../.oughta/rigs/own/test.rs\"]\nmod own;\n", "src/rig/types.rs": "#[path = \"../../.oughta/rigs/unit/unit.rs\"]\nmod unit;\n"}
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (Inputs(rigs = {"good": starlark}, files = {}), Verdict.Pass),
            # A rig whose verdict is a native test outside the boundary, run either way.
            (Inputs(rigs = {"wrapper": wrapper, "good": starlark}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"good": command}, files = {}), Verdict.Fail),
            # However it's spaced or quoted, and with cargo nextest too.
            (Inputs(rigs = {"tight": command.replace(", ", ",")}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"split": command.replace(", ", ",\n    ")}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"single": command.replace("\"", "'")}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"nextest": "ctx.run_command([" + RUNNING[2].replace(",", ", ") + ", \"run\"])"}, files = {}), Verdict.Fail),
            # A comment that mentions it runs nothing.
            (Inputs(rigs = {"says": "# " + command + "\n" + starlark}, files = {}), Verdict.Pass),
            # Through a shared helper, or a shared file that helper loads, or a loaded rig.
            (Inputs(rigs = {"user": "load(\"shared:x.star\", \"check\")\n" + starlark}, files = {}, shared = {"x.star": "def check(ctx):\n    return " + command}), Verdict.Fail),
            (Inputs(rigs = {"user": "load(\"shared:x.star\", \"check\")\n" + starlark}, files = {}, shared = {"x.star": "load(\"y.star\", \"run\")\n", "y.star": command}), Verdict.Fail),
            # An ought about the suite may run its tests, but a rig that loads its runner may not.
            (Inputs(rigs = {"suite": command}, files = {}, about_the_suite = ["suite"]), Verdict.Pass),
            (Inputs(rigs = {"user": "load(\"rig:suite\", \"check\")\n" + starlark, "suite": "def check(ctx):\n    return " + command}, files = {}, about_the_suite = ["suite"]), Verdict.Fail),
            # The shared file that defines the runners doesn't count for the rigs that load it.
            (Inputs(rigs = {"user": "load(\"shared:" + RUNNERS + "\", \"run_rig_tests\")\n" + starlark}, files = {}, shared = {RUNNERS: "def runs(ctx):\n    return " + command}), Verdict.Pass),
            (Inputs(rigs = {"tests_the_helper": loads_only}, files = {}), Verdict.Pass),
            # Tests in the rig's own folder, wired in; then wired to a file elsewhere, or not at all.
            (Inputs(rigs = {"own": own, "unit": unit}, files = wired), Verdict.Pass),
            (Inputs(rigs = {"own": own}, files = {WIRING: "#[path = \"../tests/own.rs\"]\nmod own;\n"}), Verdict.Fail),
            (Inputs(rigs = {"unit": unit}, files = {"src/rig/types.rs": "mod unit;\n"}), Verdict.Fail),
        ])
    )
