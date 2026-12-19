# Runs oughta on a throwaway project with a named pipe in a rig folder and one in .oughta/shared/:
# lock, status and run must each end, the run reading the ought.
#
# Named pipes are a Unix thing: elsewhere the cue says not now, and the probe has nothing to
# check, so it passes.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

PASSING = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"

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

def cue(ctx: Context[str]) -> bool:
    return on_unix(ctx) and changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    if not on_unix(ctx):
        return Verdict.Pass
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/one.yaml", "intent: One statement.\n\na:\n  intent: A holds.\n  when: always\n")
    steps += write(".oughta/rigs/a/rig.star", PASSING)
    steps += write(".oughta/shared/notes.txt", "notes\n")
    steps += run(["mkfifo", ".oughta/rigs/a/pipe", ".oughta/shared/pipe"])
    steps += run([bin, "lock"])
    steps += run([bin, "status"])
    steps += run([bin, "run", "--skip-cue"])
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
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
