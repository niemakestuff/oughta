# Runs oughta on a throwaway project whose rig passes ARGUMENTS to `git rev-parse --sq-quote`,
# which prints its arguments back quoted for sh, and fails with that as the reason. No shell may
# have expanded, split or joined them.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

# Spaces, quotes, *, $VAR, %VAR%, |, an empty argument and a trailing backslash.
ARGUMENTS = ["a b", "*", "$HOME", "|", "\"q\"", "%PATH%", "it's", "", "x\\"]

SPEC = "intent: t\n\nx:\n  intent: X.\n  when: always\n"

RIG = """def probe(ctx: ProbeContext) -> Verdict:
    out = ctx.run_command(["git", "rev-parse", "--sq-quote"] + ARGUMENTS)
    if not out.is_ok:
        return Verdict.Unknown(out.error.message)
    return Verdict.Fail(out.value.standard_output.strip())

def main() -> Rig:
    return Rig().set_probe(probe)
"""

def quoted(arguments: list[str]) -> str:
    """What git prints: each argument in single quotes, a single quote as '\\''."""
    return " ".join(["'" + a.replace("'", "'\\''") + "'" for a in arguments])

# What the rig's command printed (its reason), or why it didn't (verdict and reason).
Reading = record(verdict = str, reason = str)

def judge(reading: Reading) -> Verdict:
    if reading.verdict != "FAIL":
        return Verdict.Fail("the rig's command didn't run: %s %s" % (reading.verdict, reading.reason))
    if reading.reason != quoted(ARGUMENTS):
        return Verdict.Fail("the program got `%s`, not `%s`" % (reading.reason, quoted(ARGUMENTS)))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/.
def probe(ctx: ProbeContext, CARGO_TARGET_DIR: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    steps += write("oughts/t.yaml", SPEC)
    steps += write(".oughta/rigs/x/rig.star", "ARGUMENTS = %s\n\n%s" % (json.encode(ARGUMENTS), RIG))
    steps += run([bin, "lock", "x"])
    steps += run([bin, "run", "x", "--format", "json"])
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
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
    return judge(Reading(verdict = rows[0]["verdict"], reason = rows[0]["reason"]))

def drill(param: Reading) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill, cases = [
            (Reading(verdict = "FAIL", reason = "'a b' '*' '$HOME' '|' '\"q\"' '%PATH%' 'it'\\''s' '' 'x\\'"), Verdict.Pass),
            # Split on the space, and the empty argument dropped.
            (Reading(verdict = "FAIL", reason = "'a' 'b' '*' '$HOME' '|' '\"q\"' '%PATH%' 'it'\\''s' 'x\\'"), Verdict.Fail),
            # Expanded by a shell.
            (Reading(verdict = "FAIL", reason = "'a b' 'Cargo.toml' '/home/me' '|' '\"q\"' '%PATH%' 'it'\\''s' '' 'x\\'"), Verdict.Fail),
            # The quotes eaten.
            (Reading(verdict = "FAIL", reason = "'a b' '*' '$HOME' '|' 'q' '%PATH%' 'it'\\''s' '' 'x\\'"), Verdict.Fail),
            (Reading(verdict = "UNKNOWN", reason = "git not found"), Verdict.Fail),
        ])
    )
