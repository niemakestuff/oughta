load("shared:changed.star", "changed")

TYPES = ["feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert"]

def conforms(subject: str) -> bool:
    """`type: description`, `type(scope): description`, with an optional `!` before the colon."""
    colon = subject.find(": ")
    if colon <= 0:
        return False
    head = subject[:colon]
    description = subject[colon + 2:]
    if description.strip() == "" or description.startswith(" "):
        return False
    if head.endswith("!"):
        head = head[:-1]
    kind = head
    if "(" in head:
        if not head.endswith(")"):
            return False
        kind = head[:head.find("(")]
        scope = head[head.find("(") + 1:-1]
        if scope.strip() == "" or "(" in scope or ")" in scope:
            return False
    return kind in TYPES

def judge(subjects: list[str]) -> Verdict:
    bad = [subject for subject in subjects if not conforms(subject)]
    if len(bad) > 0:
        return Verdict.Fail("%d commit(s) don't follow Conventional Commits:\n%s" % (len(bad), "\n".join(bad)))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, [])

def probe(ctx: Context) -> Verdict:
    revisions = "HEAD"
    tag = ctx.run_command(["git", "describe", "--tags", "--abbrev=0"])
    if not tag.is_ok:
        return Verdict.Unknown("could not run git: %s" % tag.error.message)
    if tag.value.exit_code == 0 and tag.value.standard_output.strip() != "":
        revisions = "%s..HEAD" % tag.value.standard_output.strip()
    log = ctx.run_command(["git", "log", "--no-merges", "--format=%s", revisions])
    if not log.is_ok:
        return Verdict.Unknown("could not run git: %s" % log.error.message)
    if log.value.exit_code != 0:
        return Verdict.Unknown("git log %s exited %d: %s" % (revisions, log.value.exit_code, log.value.standard_error.strip()))
    subjects = [line for line in log.value.standard_output.splitlines() if line.strip() != ""]
    return judge(subjects)

def drill(param: list[str]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (["feat(run): run cues and probes in parallel", "fix: handle an empty spec", "chore: scaffold the crate"], Verdict.Pass),
            (["feat!: drop the old lock format", "refactor(spec)!: rename the loader", "revert: undo the cap"], Verdict.Pass),
            ([], Verdict.Pass),
            (["feat(run): ok", "Update README"], Verdict.Fail),
            (["feature: add things"], Verdict.Fail),
            (["fix(): empty scope"], Verdict.Fail),
            (["fix:no space"], Verdict.Fail),
            (["fix: "], Verdict.Fail),
            (["Feat: capitalized type"], Verdict.Fail),
            (["fix(run: unclosed scope"], Verdict.Fail),
        ])
    )
