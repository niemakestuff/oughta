# debug_check_can_fail: mutation testing. Makes a temporary copy of the project (a git worktree at
# HEAD), applies mutant.patch to it (debug = true), and runs no_debug_in_production's probe there.
# The loaded rig's folder is part of this rig's hash.

load("rig:no_debug_in_production", target_judge = "judge", target_probe = "probe")

TARGET = "no_debug_in_production"
PATCH = ".oughta/rigs/debug_check_can_fail/mutant.patch"

# The decision logic, shared by the probe and the drill probe: the target must fail on the mutant.
def judge_mutant(verdict: Verdict) -> Verdict:
    if verdict.kind == Verdict.Fail:
        return Verdict.Pass
    if verdict.kind == Verdict.Pass:
        return Verdict.Fail("%s passed on a copy with debug = true" % TARGET)
    return Verdict.Unknown("%s couldn't tell on the mutant: %s" % (TARGET, verdict.reason))

# Runs git; its trimmed standard output, or None on any failure.
def git(ctx: Context, arguments: list[str]) -> str | None:
    result = ctx.run_command(["git"] + arguments)
    if not result.is_ok or result.value.exit_code != 0:
        return None
    return result.value.standard_output.strip()

# previous_reading is None after any change to this rig or to the rig it loads.
def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass

def probe(ctx: ProbeContext, TMPDIR: str = "", TEMP: str = "") -> Verdict:
    top = git(ctx, ["rev-parse", "--show-toplevel"])
    prefix = git(ctx, ["rev-parse", "--show-prefix"])        # the project's folder inside the repository
    if top == None or prefix == None:
        return Verdict.Unknown("needs a git checkout")
    copy = (TMPDIR or TEMP or "/tmp") + "/oughta-mutant-" + ctx.ought_name
    git(ctx, ["worktree", "remove", "--force", copy])          # left over from an interrupted reading
    if git(ctx, ["worktree", "add", "--detach", "--force", copy]) == None:
        return Verdict.Unknown("could not create a copy at " + copy)
    subject = copy + "/" + prefix
    verdict = Verdict.Unknown("could not apply mutant.patch to the copy")
    if git(ctx, ["-C", subject, "apply", top + "/" + prefix + PATCH]) != None:
        verdict = judge_mutant(target_probe(ctx.create_context_for_rig(TARGET, subject_root = subject)))
    git(ctx, ["worktree", "remove", "--force", copy])
    return verdict

# param: the mutated config text. Calls the target's own decision logic on it.
def drill_case(param: str) -> Verdict:
    return judge_mutant(target_judge(param))

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 30000)
        .set_drill_probe(drill_case, cases = [
            ("[server]\nport = 8080\ndebug = true\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug=true\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug = false\n", Verdict.Fail),
        ])
    )
