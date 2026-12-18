# Every rig's check is inside the hashing boundary. The rigs in backlog.txt still pass or fail
# on a native test in tests/ (outside the boundary) and are to be moved inside; any other rig
# that runs a native test fails this ought, so no new one appears.

load("shared:changed.star", "changed")

BACKLOG = ".oughta/rigs/checks_inside_the_boundary/backlog.txt"

# Built from pieces so this file doesn't match itself. A rig that only loads the shared helper to
# test its judging (native_test_probes_run_every_named_test) runs no test.
CARGO_TEST_RUNNER = "run_" + "tests("
CARGO_TEST_COMMAND = "\"cargo\", " + "\"test\""

def runs_native_tests(text: str) -> bool:
    return CARGO_TEST_RUNNER in text or CARGO_TEST_COMMAND in text

def judge(rigs: dict[str, str], backlog: list[str]) -> Verdict:
    offenders = []
    for name in sorted(rigs.keys()):
        if runs_native_tests(rigs[name]) and name not in backlog:
            offenders.append(name)
    if offenders:
        return Verdict.Fail("these rigs check a behavior by running a native test, outside the boundary: %s" % ", ".join(offenders))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, [".oughta/rigs"])

def probe(ctx: Context) -> Verdict:
    listing = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", ".oughta/rigs"])
    if not listing.is_ok or listing.value.exit_code != 0:
        return Verdict.Unknown("could not list the rigs with git")
    backlog = ctx.read_file(BACKLOG)
    if not backlog.is_ok:
        return Verdict.Unknown(backlog.error.message)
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
    return judge(rigs, backlog.value.splitlines())

def drill(ctx: Context, param: dict[str, str]) -> Verdict:
    return judge(param, ["old_wrapper"])

def main() -> Rig:
    wrapper = "    return " + CARGO_TEST_RUNNER + "ctx, [\"g01_\"])"
    loads_only = "load(\"shared:cargo_test.star\", \"judge_tests\")"
    starlark = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass"
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            ({"old_wrapper": wrapper, "good": starlark}, Verdict.Pass),
            ({"old_wrapper": wrapper, "new_wrapper": wrapper}, Verdict.Fail),
            ({"good": "ctx.run_command([" + CARGO_TEST_COMMAND + ", \"x\"])"}, Verdict.Fail),
            ({"tests_the_helper": loads_only}, Verdict.Pass),
        ])
    )
