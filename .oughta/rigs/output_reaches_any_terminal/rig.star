# Runs `oughta init`, then `oughta status`, on a terminal in a throwaway project, once with TERM
# unset and once with TERM=xterm-256color, and checks what the terminal showed. The terminal is a
# pseudo-terminal on Linux and macOS; on Windows, the pair of pipes an MSYS2 terminal such as Git
# Bash's uses, which oughta takes for a terminal but which isn't the Windows console. Without TERM
# is the round that reaches anstream's Windows console branch on Windows; xterm-256color is the
# colored path on every system.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

SPEC = "intent: t\n\nx:\n  intent: X.\n  checked: always\n"

# Each command run on the terminal: its name, its arguments and a line it must show there.
COMMANDS = [
    ("init", ["init", "--agents-md", "no", "--ci-setup", "none"], "AGENTS.md: skipped"),
    ("status", ["status"], "MISSING"),
]

# The TERM of each round, "" for unset.
TERMS = ["", "xterm-256color"]

# What one command did on the terminal, with TERM set to `term` ("" for unset).
Shown = record(command = str, term = str, exit_code = int | None, shown = str, stderr = str)

def judge(seen: list[Shown]) -> Verdict:
    problems = []
    wanted = {command[0]: command[2] for command in COMMANDS}
    for s in seen:
        where = "on the terminal with TERM=%s" % s.term if s.term != "" else "on the terminal without TERM"
        if s.exit_code != 0:
            problems.append("oughta %s exited %s %s: %s" % (s.command, s.exit_code, where, s.stderr.strip()))
        elif wanted.get(s.command, "") not in s.shown:
            problems.append("oughta %s showed no `%s` %s: `%s`" % (s.command, wanted.get(s.command, ""), where, s.shown.strip()))
    for term in TERMS:
        for command in COMMANDS:
            name = command[0]
            if not [s for s in seen if s.term == term and s.command == name]:
                problems.append("oughta %s wasn't run with TERM=%s" % (name, term) if term != "" else "oughta %s wasn't run without TERM" % name)
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

# The probe's minimal environment has no TERM: a round without one passes none.
def probe(ctx: ProbeContext) -> Verdict:
    bin = oughta()
    seen = []
    for term in TERMS:
        env = {"TERM": term} if term != "" else {}
        steps = run([bin] + COMMANDS[0][1], terminal = True, env = env)
        steps += write("oughts/t.yaml", SPEC)
        steps += run([bin] + COMMANDS[1][1], terminal = True, env = env)
        done = sandbox(ctx, steps)
        if type(done) != "list":
            return done
        for n in range(len(COMMANDS)):
            out = done[n]
            seen.append(Shown(command = COMMANDS[n][0], term = term, exit_code = out["exit_code"], shown = out["stdout"], stderr = out["stderr"]))
    return judge(seen)

def drill(param: list[Shown]) -> Verdict:
    return judge(param)

def main() -> Rig:
    init = "Created oughts/\nAGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section).\n"
    status = "? UNKNOWN  t\n! MISSING    x  not locked yet\n"
    colored = "? UNKNOWN  t\n\x1b[33m! MISSING\x1b[0m    x  not locked yet\n"
    plain = [Shown(command = "init", term = "", exit_code = 0, shown = init, stderr = ""), Shown(command = "status", term = "", exit_code = 0, shown = status, stderr = "")]
    styled = [Shown(command = "init", term = "xterm-256color", exit_code = 0, shown = init, stderr = ""), Shown(command = "status", term = "xterm-256color", exit_code = 0, shown = colored, stderr = "")]
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (plain + styled, Verdict.Pass),
            ([Shown(command = "init", term = "", exit_code = 2, shown = "", stderr = "E0104: <stdout>: The handle is invalid. (os error 6)\n"), plain[1]] + styled, Verdict.Fail),
            # Nothing reached the terminal.
            ([plain[0], Shown(command = "status", term = "", exit_code = 0, shown = "", stderr = "")] + styled, Verdict.Fail),
            # Only the round with TERM set fails: by its exit code, then with nothing shown.
            (plain + [Shown(command = "init", term = "xterm-256color", exit_code = 2, shown = "", stderr = "E0104: <stdout>: The handle is invalid. (os error 6)\n"), styled[1]], Verdict.Fail),
            (plain + [styled[0], Shown(command = "status", term = "xterm-256color", exit_code = 0, shown = "", stderr = "")], Verdict.Fail),
            # A round, or one of its commands, never ran.
            (plain, Verdict.Fail),
            (plain + [styled[0]], Verdict.Fail),
        ])
    )
