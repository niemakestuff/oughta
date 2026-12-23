# Runs oughta on a throwaway project holding the batch files next to this rig, which print their
# first four arguments as cmd.exe hands them over; the project's rig runs each of them through
# ctx.run_command and fails with what it saw, as JSON. Only Windows runs a .bat or .cmd file
# through cmd.exe.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

FOLDER = ".oughta/rigs/batch_file_arguments_quoted_on_windows/"
SCRIPTS = ["args.bat", "args.cmd"]
ARGUMENTS = ["a b", "%PATH%", "x&y", "plain"]
EXPECTED = "[\"a b\"] [\"%PATH%\"] [\"x&y\"] [plain]"
UNSAFE = "l\nm"

SPEC = "intent: t\n\nx:\n  intent: X.\n  checked: always\n"

# The throwaway project's rig, after SCRIPTS, ARGUMENTS and UNSAFE.
RIG = """def probe(ctx: ProbeContext) -> Verdict:
    seen = []
    for script in SCRIPTS:
        given = ctx.run_command(["scripts/" + script] + ARGUMENTS)
        printed = given.value.standard_output.strip() if given.is_ok else "couldn't run it: " + given.error.message
        unsafe = ctx.run_command(["scripts/" + script, UNSAFE])
        error = unsafe.error.message if not unsafe.is_ok else ""
        seen.append({"script": script, "printed": printed, "unsafe_error": error})
    return Verdict.Fail(json.encode(seen))

def main() -> Rig:
    return Rig().probe(probe)
"""

# What a script printed for ARGUMENTS, and the error starting it with UNSAFE ("" if it started).
Seen = record(script = str, printed = str, unsafe_error = str)

def judge(seen: list[Seen]) -> Verdict:
    problems = []
    for s in seen:
        if s.printed != EXPECTED:
            problems.append("%s got `%s`, not `%s`" % (s.script, s.printed, EXPECTED))
        if not s.unsafe_error.startswith("couldn't start `"):
            problems.append("%s with an argument holding a line break: `%s`, not an error that it couldn't start" % (s.script, s.unsafe_error))
    if len(seen) != len(SCRIPTS):
        problems.append("ran %d of the %d scripts" % (len(seen), len(SCRIPTS)))
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

# OS: Windows_NT on Windows; elsewhere no batch file runs through cmd.exe, so there's nothing to
# read here and the cue says not now.
def cue(ctx: CueContext[str], OS: str = "") -> bool:
    return OS == "Windows_NT" and changed(ctx, SOURCE)

def probe(ctx: ProbeContext, OS: str = "") -> Verdict:
    if OS != "Windows_NT":
        return Verdict.Pass
    bin = oughta()
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/t.yaml", SPEC)
    for script in SCRIPTS:
        text = ctx.read_file(FOLDER + script)
        if not text.is_ok:
            return Verdict.Unknown("couldn't read %s: %s" % (script, text.error.message))
        steps += write("scripts/" + script, text.value)
    constants = "SCRIPTS = %s\nARGUMENTS = %s\nUNSAFE = %s\n\n" % (json.encode(SCRIPTS), json.encode(ARGUMENTS), json.encode(UNSAFE))
    steps += write(".oughta/rigs/x/rig.star", constants + RIG)
    steps += run([bin, "lock", "x"])
    steps += run([bin, "run", "x", "--format", "json"])
    done = sandbox(ctx, steps)
    if type(done) != "list":
        return done
    for out in done[:2]:
        if out["exit_code"] != 0:
            return Verdict.Fail("oughta init or lock failed: %s%s" % (out["stdout"], out["stderr"]))
    if done[2]["exit_code"] == None:
        return Verdict.Fail("oughta run didn't end within 60 seconds")
    if done[2]["exit_code"] not in [0, 1]:
        return Verdict.Fail("oughta run exited %d: %s" % (done[2]["exit_code"], done[2]["stderr"]))
    rows = json.decode(done[2]["stdout"])["oughts"]
    if len(rows) != 1:
        return Verdict.Fail("oughta run read %d oughts, not 1" % len(rows))
    if rows[0]["verdict"] != "FAIL":
        return Verdict.Fail("the rig's commands didn't run: %s %s" % (rows[0]["verdict"], rows[0]["reason"]))
    return judge([Seen(script = s["script"], printed = s["printed"], unsafe_error = s["unsafe_error"]) for s in json.decode(rows[0]["reason"])])

def drill(param: list[Seen]) -> Verdict:
    return judge(param)

def main() -> Rig:
    refused = "couldn't start `x`: batch file arguments are invalid"
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            ([Seen(script = s, printed = EXPECTED, unsafe_error = refused) for s in SCRIPTS], Verdict.Pass),
            ([Seen(script = s, printed = "[\"a b\"] [\"C:\Windows\"] [\"x&y\"] [plain]", unsafe_error = refused) for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = s, printed = "[a] [b] [%PATH%] [x]", unsafe_error = refused) for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = s, printed = EXPECTED, unsafe_error = "") for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = "args.bat", printed = EXPECTED, unsafe_error = refused)], Verdict.Fail),
        ])
    )
