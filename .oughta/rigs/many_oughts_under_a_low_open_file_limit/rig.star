# Runs oughta on a throwaway project of 100 oughts whose rigs only pass, started from sh with a
# soft limit of 64 open files: the run must read all 100.
#
# The statement is about Unix only: elsewhere the cue says not now, and the probe has nothing to
# check, so it passes.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

COUNT = 100

PASSING = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"

# The run, from the throwaway project, where the sandbox helper copied oughta to ../bin.
RUN = "ulimit -S -n 64 && exec ../bin/oughta run --skip-cue"

# What the run did: its exit code and output.
Seen = record(exit_code = int, output = str)

def judge(seen: Seen) -> Verdict:
    if seen.exit_code != 0:
        return Verdict.Fail("the run exited %d: %s" % (seen.exit_code, seen.output.strip()))
    if ("%d passed" % COUNT) not in seen.output:
        return Verdict.Fail("the run didn't read all %d oughts: %s" % (COUNT, seen.output.strip()))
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
    spec = "intent: Many statements.\n"
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    for n in range(COUNT):
        spec += "\no%d:\n  intent: Statement %d holds.\n  when: always\n" % (n, n)
        steps += write(".oughta/rigs/o%d/rig.star" % n, PASSING)
    steps += write("oughts/many.yaml", spec)
    steps += run([bin, "lock"])
    steps += run(["sh", "-c", RUN])
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    for out in done[:2]:
        if out["exit_code"] != 0:
            return Verdict.Fail("oughta init or lock failed: %s%s" % (out["stdout"], out["stderr"]))
    code = done[2]["exit_code"]
    if code == None:
        return Verdict.Fail("oughta run didn't end within 60 seconds")
    return judge(Seen(exit_code = code, output = done[2]["stdout"] + done[2]["stderr"]))

def drill(param: Seen) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Seen(exit_code = 0, output = "100 passed · 0.4s total\n"), Verdict.Pass),
            (Seen(exit_code = 2, output = "E0104: .oughta/rigs/o70/state/.lock: Too many open files (os error 24)\n"), Verdict.Fail),
            (Seen(exit_code = 1, output = "60 passed, 40 errors · 0.4s total\n"), Verdict.Fail),
            (Seen(exit_code = 0, output = "40 passed · 0.4s total\n"), Verdict.Fail),
        ])
    )
