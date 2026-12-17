load("shared:changed.star", "changed")

# One commit: its title (subject line) and the rest of its message.
Commit = record(title = str, body = str)

# Lines that attribute a commit to a person, a tool or a session (compared in lowercase).
# Built from parts so this rig's own source never reads as one.
ATTRIBUTION = ["co-" + "authored-by:", "generated " + "with", "generated " + "by", "claude.ai/" + "code/session"]

def problems_of(commit: Commit) -> list[str]:
    found = []
    colon = commit.title.find(": ")
    description = commit.title[colon + 2:] if colon > 0 else commit.title
    if description != "" and description[0] != description[0].lower():
        found.append("the description doesn't start in lowercase")
    if commit.title.endswith("."):
        found.append("the title ends with a period")
    for line in commit.body.splitlines():
        lowered = line.strip().lower()
        for marker in ATTRIBUTION:
            if marker in lowered:
                found.append("attribution: %s" % line.strip())
    return found

def judge(commits: list[Commit]) -> Verdict:
    bad = []
    for commit in commits:
        found = problems_of(commit)
        if len(found) > 0:
            bad.append("%s (%s)" % (commit.title, "; ".join(found)))
    if len(bad) > 0:
        return Verdict.Fail("%d commit(s) don't follow the commit style:\n%s" % (len(bad), "\n".join(bad)))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, [])

SEPARATOR = "--oughta-commit--"

def probe(ctx: Context) -> Verdict:
    revisions = "HEAD"
    tag = ctx.run_command(["git", "describe", "--tags", "--abbrev=0"])
    if not tag.is_ok:
        return Verdict.Unknown("could not run git: %s" % tag.error.message)
    if tag.value.exit_code == 0 and tag.value.standard_output.strip() != "":
        revisions = "%s..HEAD" % tag.value.standard_output.strip()
    log = ctx.run_command(["git", "log", "--no-merges", "--format=%s%n%b" + SEPARATOR, revisions])
    if not log.is_ok:
        return Verdict.Unknown("could not run git: %s" % log.error.message)
    if log.value.exit_code != 0:
        return Verdict.Unknown("git log %s exited %d: %s" % (revisions, log.value.exit_code, log.value.standard_error.strip()))
    commits = []
    for chunk in log.value.standard_output.split(SEPARATOR):
        text = chunk.strip("\n")
        if text.strip() == "":
            continue
        lines = text.split("\n")
        commits.append(Commit(title = lines[0], body = "\n".join(lines[1:])))
    return judge(commits)

def drill(param: list[Commit]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            ([Commit(title = "feat(run): run cues in parallel", body = ""), Commit(title = "fix: handle `--drift` lists", body = "The list was split on spaces.\n")], Verdict.Pass),
            ([], Verdict.Pass),
            ([Commit(title = "feat(run): Run cues in parallel", body = "")], Verdict.Fail),
            ([Commit(title = "fix: handle an empty spec.", body = "")], Verdict.Fail),
            ([Commit(title = "fix: handle an empty spec", body = "\nCo-Authored-By: Someone <a@b.c>\n")], Verdict.Fail),
            ([Commit(title = "docs: explain drift", body = "Generated with a tool\n")], Verdict.Fail),
            ([Commit(title = "chore: tidy", body = "https://claude.ai/code/session_0123\n")], Verdict.Fail),
        ])
    )
