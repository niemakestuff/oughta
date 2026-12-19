# Runs `oughta init` in a throwaway project whose AGENTS.md is a folder, which init can't read
# as text, the way it can't read one that isn't UTF-8: told to leave AGENTS.md alone, or re-run
# without a flag, init must succeed and set up CI; told to write the section, it must refuse.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "read", "run", "sandbox", "write")

WORKFLOW = ".github/workflows/oughta.yml"
KEPT = "AGENTS.md/mine.txt"

# What happened: each init's exit code, stdout and stderr, then the workflow and the file
# inside the AGENTS.md folder (None when missing).
Init = record(exit_code = int | None, stdout = str, stderr = str)
Seen = record(skip = Init, rerun = Init, write = Init, workflow = str | None, kept = str | None)

def judge(seen: Seen) -> Verdict:
    problems = []
    if seen.skip.exit_code != 0:
        problems.append("init --agents-md no exited %s: %s" % (seen.skip.exit_code, seen.skip.stderr.strip()))
    if seen.workflow == None or not seen.workflow.startswith("name: oughta\n"):
        problems.append("init --agents-md no --ci-setup github wrote no workflow")
    if seen.rerun.exit_code != 0:
        problems.append("a plain re-run exited %s: %s" % (seen.rerun.exit_code, seen.rerun.stderr.strip()))
    elif not [l for l in seen.rerun.stdout.splitlines() if l.startswith("AGENTS.md: ") and "left as it is" in l]:
        problems.append("a plain re-run doesn't say it left AGENTS.md as it is:\n%s" % seen.rerun.stdout)
    if seen.write.exit_code != 2 or not seen.write.stderr.startswith("E0104: "):
        problems.append("init --agents-md yes exited %s, not 2 with E0104: %s" % (seen.write.exit_code, seen.write.stderr.strip()))
    if seen.kept != "mine":
        problems.append("what AGENTS.md held is gone: %s" % seen.kept)
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def as_init(done: dict) -> Init:
    return Init(exit_code = done["exit_code"], stdout = done["stdout"], stderr = done["stderr"])

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = write(KEPT, "mine")
    steps += run([bin, "init", "--agents-md", "no", "--ci-setup", "github"])
    steps += run([bin, "init"])
    steps += run([bin, "init", "--agents-md", "yes"])
    steps += read(WORKFLOW)
    steps += read(KEPT)
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    return judge(Seen(
        skip = as_init(done[0]),
        rerun = as_init(done[1]),
        write = as_init(done[2]),
        workflow = done[3]["text"],
        kept = done[4]["text"],
    ))

def drill(param: Seen) -> Verdict:
    return judge(param)

OK = Init(exit_code = 0, stdout = "AGENTS.md: no oughta section; left as it is (`oughta init --agents-md yes` writes it).\n", stderr = "")
REFUSED = Init(exit_code = 2, stdout = "", stderr = "E0104: AGENTS.md: Is a directory (os error 21)\n")
GOOD = Seen(skip = OK, rerun = OK, write = REFUSED, workflow = "name: oughta\n\non:\n", kept = "mine")

def changed_seen(skip: Init = OK, rerun: Init = OK, write: Init = REFUSED, workflow: str | None = GOOD.workflow, kept: str | None = "mine") -> Seen:
    return Seen(skip = skip, rerun = rerun, write = write, workflow = workflow, kept = kept)

def main() -> Rig:
    unread = Init(exit_code = 2, stdout = "", stderr = REFUSED.stderr)
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # Refused though told to leave AGENTS.md alone.
            (changed_seen(skip = unread, workflow = None), Verdict.Fail),
            (changed_seen(rerun = unread), Verdict.Fail),
            # A re-run that says nothing about AGENTS.md.
            (changed_seen(rerun = Init(exit_code = 0, stdout = "", stderr = "")), Verdict.Fail),
            # Written over, or the section put somewhere else.
            (changed_seen(write = OK), Verdict.Fail),
            (changed_seen(kept = None), Verdict.Fail),
        ])
    )
