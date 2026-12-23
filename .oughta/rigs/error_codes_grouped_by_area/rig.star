load("shared:changed.star", "DOCS", "changed")

# Every error code, read from the names of its pages in docs/errors/ (every_error_code_has_a_page
# ties the pages to the codes in src/), is in one of the groups, and none is retired. Every code
# whose page was ever deleted from git history is retired, so it's listed and never used again.
GROUPS = {
    "01": "the command line and help",
    "02": "drift",
    "03": "the spec",
    "04": "rig runtime",
    "05": "the lock",
    "06": "audit logs",
    "07": "runs",
    "08": "init",
}

# Codes taken out of use: never given to another error.
RETIRED = []

# pages: the file names in docs/errors/ now; deleted: those of every page ever deleted from it.
Errors = record(pages = list[str], deleted = list[str])

def judge(errors: Errors) -> Verdict:
    pages = errors.pages
    problems = []
    for page in pages:
        code = page.removesuffix(".md")
        if len(code) != 5 or not code.startswith("E") or not code[1:].isdigit() or not page.endswith(".md"):
            problems.append("%s isn't named after an error code (E and four digits)" % page)
        elif code[1:3] not in GROUPS:
            problems.append("%s is in no group: the groups are %s" % (code, ", ".join(["E" + g for g in sorted(GROUPS.keys())])))
        elif code in RETIRED:
            problems.append("%s is retired and can't be used again" % code)
    if len(pages) == 0:
        problems.append("no error pages")
    for code in sorted({page.removesuffix(".md"): True for page in errors.deleted}.keys()):
        if code not in RETIRED:
            problems.append("%s's page was deleted, so it's retired: list it in RETIRED" % code)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    listed = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", "docs/errors"])
    if not listed.is_ok:
        return Verdict.Unknown("could not run git: %s" % listed.error.message)
    if listed.value.exit_code != 0:
        return Verdict.Unknown("git ls-files exited %d: %s" % (listed.value.exit_code, listed.value.standard_error.strip()))
    pages = []
    for path in listed.value.standard_output.splitlines():
        # Listed by git but deleted in the working tree: not a page any more.
        if ctx.read_file(path).is_ok:
            pages.append(path.removeprefix("docs/errors/"))
    # Retired codes: every page deleted in any commit, renames counted as deletions.
    log = ctx.run_command(["git", "log", "--no-renames", "--diff-filter=D", "--name-only", "--format=", "--", "docs/errors"])
    if not log.is_ok:
        return Verdict.Unknown("could not run git: %s" % log.error.message)
    if log.value.exit_code != 0:
        return Verdict.Unknown("git log exited %d: %s" % (log.value.exit_code, log.value.standard_error.strip()))
    deleted = [path.removeprefix("docs/errors/") for path in log.value.standard_output.splitlines() if path.strip()]
    return judge(Errors(pages = pages, deleted = deleted))

def drill(param: Errors) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (Errors(pages = ["E0101.md", "E0420.md", "E0802.md"], deleted = []), Verdict.Pass),
            (Errors(pages = ["E0101.md", "E0901.md"], deleted = []), Verdict.Fail),
            (Errors(pages = ["E0001.md"], deleted = []), Verdict.Fail),
            (Errors(pages = ["E101.md"], deleted = []), Verdict.Fail),
            (Errors(pages = ["E0101.txt"], deleted = []), Verdict.Fail),
            (Errors(pages = [], deleted = []), Verdict.Fail),
            # A deleted page whose code isn't listed as retired, gone or used again.
            (Errors(pages = ["E0101.md"], deleted = ["E0102.md"]), Verdict.Fail),
            (Errors(pages = ["E0101.md", "E0102.md"], deleted = ["E0102.md"]), Verdict.Fail),
        ])
    )
