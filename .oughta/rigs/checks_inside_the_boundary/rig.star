# Every rig's check is inside the hashing boundary. A rig may run native tests that live in its
# own folder (shared:cargo_test.star's run_rig_tests): test.rs, wired into the `rigs` test target
# by tests/rigs.rs, and unit.rs, declared as a module of a src/ module. A rig that passes or fails
# on a native test in tests/ or src/ (outside the boundary) fails this ought.

load("shared:changed.star", "changed")

WIRING = "tests/rigs.rs"

# Built from pieces so this file doesn't match itself. A rig that only loads the shared helper to
# test its judging (native_test_probes_run_every_named_test) runs no test.
CARGO_TEST_RUNNER = "run_" + "tests("
CARGO_TEST_COMMAND = "\"cargo\", " + "\"test\""
RIG_TEST_RUNNER = "run_rig_" + "tests(ctx"

# What the judge reads: each rig's rig.star by name, and the files that wire rig folders' tests in
# (tests/rigs.rs, and src/ files), by path.
Inputs = record(rigs = dict[str, str], files = dict[str, str])

def runs_native_tests(text: str) -> bool:
    return CARGO_TEST_RUNNER in text or CARGO_TEST_COMMAND in text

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
    offenders = []
    unwired = []
    for name in sorted(inputs.rigs.keys()):
        text = inputs.rigs[name]
        if runs_native_tests(text):
            offenders.append(name)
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
    return changed(ctx, [".oughta/rigs", WIRING, "src"])

def probe(ctx: ProbeContext) -> Verdict:
    listing = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", ".oughta/rigs"])
    if not listing.is_ok or listing.value.exit_code != 0:
        return Verdict.Unknown("could not list the rigs with git")
    rigs = {}
    for path in listing.value.standard_output.splitlines():
        parts = path.split("/")
        if len(parts) == 4 and parts[3] == "rig.star":
            text = ctx.read_file(path)
            if not text.is_ok:
                return Verdict.Unknown(text.error.message)
            rigs[parts[2]] = text.value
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
    return judge(Inputs(rigs = rigs, files = files))

def drill(ctx: ProbeContext, param: Inputs) -> Verdict:
    return judge(param)

def main() -> Rig:
    wrapper = "    return " + CARGO_TEST_RUNNER + "ctx, [\"g01_\"])"
    loads_only = "load(\"shared:cargo_test.star\", \"judge_tests\")"
    starlark = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass"
    own = "    return " + RIG_TEST_RUNNER + ", [\"own\"])\n"
    unit = "    return " + RIG_TEST_RUNNER + ", unit_tests = [\"unit\"], unit_module = \"rig::types\")\n"
    wired = {WIRING: "#[path = \"../.oughta/rigs/own/test.rs\"]\nmod own;\n", "src/rig/types.rs": "#[path = \"../../.oughta/rigs/unit/unit.rs\"]\nmod unit;\n"}
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (Inputs(rigs = {"good": starlark}, files = {}), Verdict.Pass),
            # A rig whose verdict is a native test outside the boundary, run either way.
            (Inputs(rigs = {"wrapper": wrapper, "good": starlark}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"good": "ctx.run_command([" + CARGO_TEST_COMMAND + ", \"x\"])"}, files = {}), Verdict.Fail),
            (Inputs(rigs = {"tests_the_helper": loads_only}, files = {}), Verdict.Pass),
            # Tests in the rig's own folder, wired in; then wired to a file elsewhere, or not at all.
            (Inputs(rigs = {"own": own, "unit": unit}, files = wired), Verdict.Pass),
            (Inputs(rigs = {"own": own}, files = {WIRING: "#[path = \"../tests/own.rs\"]\nmod own;\n"}), Verdict.Fail),
            (Inputs(rigs = {"unit": unit}, files = {"src/rig/types.rs": "mod unit;\n"}), Verdict.Fail),
        ])
    )
