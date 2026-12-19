load("shared:changed.star", "SOURCE", "changed")

# Runs the batch files next to this rig, which print their first four arguments as cmd.exe
# hands them over. Only Windows runs a .bat or .cmd file through cmd.exe.
FOLDER = ".oughta/rigs/batch_file_arguments_quoted_on_windows/"
SCRIPTS = ["args.bat", "args.cmd"]
ARGUMENTS = ["a b", "%PATH%", "x&y", "plain"]
EXPECTED = "[\"a b\"] [\"%PATH%\"] [\"x&y\"] [plain]"
UNSAFE = "l\nm"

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
    seen = []
    for script in SCRIPTS:
        given = ctx.run_command([FOLDER + script] + ARGUMENTS)
        if not given.is_ok:
            return Verdict.Fail("couldn't run %s: %s" % (script, given.error.message))
        unsafe = ctx.run_command([FOLDER + script, UNSAFE])
        error = unsafe.error.message if not unsafe.is_ok else ""
        seen.append(Seen(script = script, printed = given.value.standard_output.strip(), unsafe_error = error))
    return judge(seen)

def drill(param: list[Seen]) -> Verdict:
    return judge(param)

def main() -> Rig:
    refused = "couldn't start `x`: batch file arguments are invalid"
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            ([Seen(script = s, printed = EXPECTED, unsafe_error = refused) for s in SCRIPTS], Verdict.Pass),
            ([Seen(script = s, printed = "[\"a b\"] [\"C:\Windows\"] [\"x&y\"] [plain]", unsafe_error = refused) for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = s, printed = "[a] [b] [%PATH%] [x]", unsafe_error = refused) for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = s, printed = EXPECTED, unsafe_error = "") for s in SCRIPTS], Verdict.Fail),
            ([Seen(script = "args.bat", printed = EXPECTED, unsafe_error = refused)], Verdict.Fail),
        ])
    )
