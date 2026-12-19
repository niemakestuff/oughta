# Runs `oughta init`, then `oughta status`, on a terminal, with TERM unset, in a throwaway project,
# and checks what the terminal showed. The terminal is a pseudo-terminal on Linux and macOS; on
# Windows, the pair of pipes an MSYS2 terminal such as Git Bash's uses, which oughta takes for a
# terminal but which isn't the Windows console.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

SPEC = "intent: t\n\nx:\n  intent: X.\n  when: always\n"

# Each command run on the terminal, and a line it must show there.
COMMANDS = [
    (["init", "--agents-md", "no", "--ci-setup", "none"], "AGENTS.md: skipped"),
    (["status"], "MISSING"),
]

# What one command did on the terminal.
Shown = record(command = str, exit_code = int | None, shown = str, stderr = str)

def judge(seen: list[Shown]) -> Verdict:
    problems = []
    for n in range(len(seen)):
        s = seen[n]
        want = COMMANDS[n][1] if n < len(COMMANDS) else ""
        if s.exit_code != 0:
            problems.append("oughta %s exited %s on the terminal: %s" % (s.command, s.exit_code, s.stderr.strip()))
        elif want not in s.shown:
            problems.append("oughta %s showed no `%s` on the terminal: `%s`" % (s.command, want, s.shown.strip()))
    if len(seen) != len(COMMANDS):
        problems.append("ran %d of the %d commands" % (len(seen), len(COMMANDS)))
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset. TERM isn't passed: the commands run without it.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin] + COMMANDS[0][0], terminal = True)
    steps += write("oughts/t.yaml", SPEC)
    steps += run([bin] + COMMANDS[1][0], terminal = True)
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    seen = []
    for n in range(len(COMMANDS)):
        out = done[n]
        seen.append(Shown(command = " ".join(COMMANDS[n][0]), exit_code = out["exit_code"], shown = out["stdout"], stderr = out["stderr"]))
    return judge(seen)

def drill(param: list[Shown]) -> Verdict:
    return judge(param)

def main() -> Rig:
    init = Shown(command = "init", exit_code = 0, shown = "Created oughts/\nAGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section).\n", stderr = "")
    status = Shown(command = "status", exit_code = 0, shown = "? UNKNOWN  t\n! MISSING    x  not locked yet\n", stderr = "")
    failed = Shown(command = "init", exit_code = 2, shown = "", stderr = "E0104: <stdout>: The handle is invalid. (os error 6)\n")
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            ([init, status], Verdict.Pass),
            ([failed, status], Verdict.Fail),
            # Nothing reached the terminal.
            ([init, Shown(command = "status", exit_code = 0, shown = "", stderr = "")], Verdict.Fail),
            ([init], Verdict.Fail),
        ])
    )
