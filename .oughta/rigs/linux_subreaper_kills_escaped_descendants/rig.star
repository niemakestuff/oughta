# Runs oughta on a throwaway project whose rig starts `sleep 300` through setsid, in a session and
# process group of its own (out of reach of a group kill), and writes its pid. Shortly after the
# run, that process must be gone (or a zombie: dead, not yet reaped).
#
# The statement is about Linux only: elsewhere the cue says not now, and the probe has nothing
# to check, so it passes.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

SPEC = "intent: t\n\nx:\n  intent: X.\n  when: always\n"

RIG = """def probe(ctx: Context) -> Verdict:
    ctx.run_command(["sh", "-c", "setsid sleep 300 > /dev/null 2>&1 & echo $! > pid.txt"])
    return Verdict.Pass

def main() -> Rig:
    return Rig().probe(probe, timeout_in_ms = 30000)
"""

# After the run: the pid, and the process's state ("" when there's no such process). Then it's
# stopped, if it was still there.
CHECK = "sleep 0.3; pid=$(cat pid.txt); state=$(ps -o stat= -p \"$pid\"); echo \"$pid:$state\"; kill \"$pid\" 2> /dev/null; true"

# What happened: the run's exit code and output, and what CHECK printed.
Seen = record(run_exit_code = int, run_output = str, check = str)

def judge(seen: Seen) -> Verdict:
    if seen.run_exit_code != 0:
        return Verdict.Fail("the run failed: %s" % seen.run_output.strip())
    pid, _, state = seen.check.strip().partition(":")
    if not pid.isdigit():
        return Verdict.Fail("the rig wrote no pid: %s" % seen.check.strip())
    state = state.strip()
    if state != "" and not state.startswith("Z"):
        return Verdict.Fail("process %s left its group and outlived the run (state %s)" % (pid, state))
    return Verdict.Pass

def on_linux(ctx: Context) -> bool:
    uname = ctx.run_command(["uname", "-s"])
    return uname.is_ok and uname.value.standard_output.strip() == "Linux"

def cue(ctx: Context[str]) -> bool:
    return on_linux(ctx) and changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    if not on_linux(ctx):
        return Verdict.Pass
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/t.yaml", SPEC)
    steps += write(".oughta/rigs/x/rig.star", RIG)
    steps += run([bin, "lock", "x"])
    steps += run([bin, "run", "x"])
    steps += run(["sh", "-c", CHECK])
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    for out in done[:2]:
        if out["exit_code"] != 0:
            return Verdict.Fail("oughta init or lock failed: %s%s" % (out["stdout"], out["stderr"]))
    code = done[2]["exit_code"]
    if code == None:
        return Verdict.Fail("oughta run didn't end within 60 seconds")
    return judge(Seen(run_exit_code = code, run_output = done[2]["stdout"] + done[2]["stderr"], check = done[3]["stdout"]))

def drill(param: Seen) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Seen(run_exit_code = 0, run_output = "", check = "4242:\n"), Verdict.Pass),
            (Seen(run_exit_code = 0, run_output = "", check = "4242:Z\n"), Verdict.Pass),
            (Seen(run_exit_code = 0, run_output = "", check = "4242:Ss\n"), Verdict.Fail),
            (Seen(run_exit_code = 0, run_output = "", check = "4242: S\n"), Verdict.Fail),
            (Seen(run_exit_code = 0, run_output = "", check = ":\n"), Verdict.Fail),
            (Seen(run_exit_code = 1, run_output = "ERROR x", check = "4242:\n"), Verdict.Fail),
        ])
    )
