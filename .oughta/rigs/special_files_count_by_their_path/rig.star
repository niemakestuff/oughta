# The rig's native test hashes a rig folder, .oughta/shared/ and .oughta/audits/, each with a named
# pipe, without waiting on them, and checks that renaming each pipe changes the hash it's part of.
# Then oughta runs on a throwaway project with a named pipe in a rig folder and one in
# .oughta/shared/: lock, status and run must each end, the run reading the ought.
#
# Named pipes are a Unix thing: elsewhere the cue says not now, and the probe has nothing to
# check, so it passes.

load("shared:cargo_test.star", "run_rig_tests")
load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

PASSING = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"

# What each command did, in order: lock, status, run.
Seen = record(codes = list, output = str)

def judge(seen: Seen) -> Verdict:
    for (command, code) in zip(["lock", "status", "run --skip-cue"], seen.codes):
        if code == None:
            return Verdict.Fail("oughta %s didn't end within 60 seconds: it read the pipe" % command)
        # status may exit 1 for an ought that isn't read yet; 2 is an error.
        if code != 0 and not (command == "status" and code == 1):
            return Verdict.Fail("oughta %s exited %d: %s" % (command, code, seen.output.strip()))
    if "1 passed" not in seen.output:
        return Verdict.Fail("the run didn't read the ought: %s" % seen.output.strip())
    return Verdict.Pass

def on_unix(ctx: Context) -> bool:
    uname = ctx.run_command(["uname", "-s"])
    return uname.is_ok and uname.value.standard_output.strip() in ["Linux", "Darwin"]

def cue(ctx: CueContext[str]) -> bool:
    return on_unix(ctx) and changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    if not on_unix(ctx):
        return Verdict.Pass
    tested = run_rig_tests(ctx, unit_tests = ["special_files_count_by_their_path"], unit_module = "hash", only_on = "unix")
    if tested.kind != Verdict.Pass:
        return tested
    bin = oughta()
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/one.yaml", "intent: One statement.\n\na:\n  intent: A holds.\n  checked: always\n")
    steps += write(".oughta/rigs/a/rig.star", PASSING)
    steps += write(".oughta/shared/notes.txt", "notes\n")
    steps += run(["mkfifo", ".oughta/rigs/a/pipe", ".oughta/shared/pipe"])
    steps += run([bin, "lock"])
    steps += run([bin, "status"])
    steps += run([bin, "run", "--skip-cue"])
    done = sandbox(ctx, steps)
    if type(done) != "list":
        return done
    for out in done[:2]:
        if out["exit_code"] != 0:
            return Verdict.Fail("oughta init or mkfifo failed: %s%s" % (out["stdout"], out["stderr"]))
    output = ""
    for out in done[2:]:
        output += (out["stdout"] or "") + (out["stderr"] or "")
    return judge(Seen(codes = [out["exit_code"] for out in done[2:]], output = output))

def drill(param: Seen) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Seen(codes = [0, 0, 0], output = "✓ PASS a\n\n1 passed · 0.1s total\n"), Verdict.Pass),
            # A command that waited on a pipe until the sandbox stopped it.
            (Seen(codes = [None], output = ""), Verdict.Fail),
            (Seen(codes = [0, 0, None], output = ""), Verdict.Fail),
            # One that failed, or a run that didn't read the ought.
            (Seen(codes = [0, 2, 0], output = "E0104: can't read pipe\n"), Verdict.Fail),
            (Seen(codes = [0, 0, 0], output = "0 passed · 0.1s total\n"), Verdict.Fail),
        ])
    )
