# Runs oughta on a throwaway project with three oughts: quick, whose probe and drill probe use
# other by name alone (without loading its rig), other, and slow, whose rig takes until the
# 5-second limit to load. `lock` and `run` of everything must take that long (so the project
# really has a slow rig); `lock quick` and `run quick` must succeed in well under it.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

SPEC = "intent: Three statements.\n\nquick:\n  intent: Quick holds.\n  when: always\n\nother:\n  intent: Other holds.\n  when: always\n\nslow:\n  intent: Slow holds.\n  when: always\n"
QUICK = "def probe(ctx: Context) -> Verdict:\n    ctx.create_ctx_for_rig(\"other\")\n    return Verdict.Pass\n\ndef drill(ctx: Context, param: int) -> Verdict:\n    ctx.create_ctx_for_rig(\"other\")\n    if param == 2:\n        return Verdict.Fail(\"two\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(drill, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
PASSING = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
# Loading this rig runs until the 5-second limit.
SLOW = "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n"

# A command after slow's rig is written, with the exit code it must give: 1 when slow is in it
# (its rig is broken), 0 for quick alone.
COMMANDS = [(["lock"], 1), (["lock", "quick"], 0), (["run"], 1), (["run", "quick"], 0)]

# A whole command must take at least this long, a targeted one less.
LIMIT_MS = 4000

# What a command did: its arguments, exit code, time taken, and output.
Timed = record(arguments = list[str], exit_code = int, ms = int, output = str)

def judge(seen: list[Timed]) -> Verdict:
    problems = []
    for n in range(len(COMMANDS)):
        arguments, code = COMMANDS[n]
        if n >= len(seen):
            problems.append("oughta %s wasn't run" % " ".join(arguments))
            continue
        s = seen[n]
        if s.exit_code != code:
            problems.append("oughta %s exited %d, not %d: %s" % (" ".join(arguments), s.exit_code, code, s.output.strip()))
        targeted = len(arguments) > 1
        if targeted and s.ms >= LIMIT_MS:
            problems.append("oughta %s took %d ms: it loaded a rig it doesn't use" % (" ".join(arguments), s.ms))
        if not targeted and s.ms < LIMIT_MS:
            problems.append("oughta %s took only %d ms: slow's rig didn't slow it down, so this shows nothing" % (" ".join(arguments), s.ms))
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/s.yaml", SPEC)
    steps += write(".oughta/rigs/quick/rig.star", QUICK)
    steps += write(".oughta/rigs/other/rig.star", PASSING)
    # Only quick and other are locked: slow has no rig yet.
    steps += run([bin, "lock"])
    steps += write(".oughta/rigs/slow/rig.star", SLOW)
    for arguments, _ in COMMANDS:
        steps += run([bin] + arguments)
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    if done[0]["exit_code"] != 0 or done[1]["exit_code"] != 1:
        return Verdict.Fail("setting up the project failed: %s%s" % (done[1]["stdout"], done[1]["stderr"]))
    seen = []
    for n in range(len(COMMANDS)):
        out = done[n + 2]
        if out["exit_code"] == None:
            return Verdict.Fail("oughta %s didn't end within 60 seconds" % " ".join(COMMANDS[n][0]))
        seen.append(Timed(arguments = COMMANDS[n][0], exit_code = out["exit_code"], ms = out["ms"], output = out["stdout"] + out["stderr"]))
    return judge(seen)

def drill(param: list[Timed]) -> Verdict:
    return judge(param)

def timings(ms: list[int], codes: list[int] = [1, 0, 1, 0]) -> list[Timed]:
    return [Timed(arguments = COMMANDS[n][0], exit_code = codes[n], ms = ms[n], output = "") for n in range(len(COMMANDS))]

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (timings([5100, 80, 5200, 90]), Verdict.Pass),
            # run quick loaded slow too.
            (timings([5100, 80, 5200, 5150]), Verdict.Fail),
            # lock quick loaded slow too.
            (timings([5100, 5050, 5200, 90]), Verdict.Fail),
            # Nothing was slow, so nothing is shown.
            (timings([100, 80, 120, 90]), Verdict.Fail),
            # run quick failed: other wasn't there to use.
            (timings([5100, 80, 5200, 90], [1, 0, 1, 1]), Verdict.Fail),
            (timings([5100, 80, 5200, 90])[:3], Verdict.Fail),
        ])
    )
