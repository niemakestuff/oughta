load("shared:changed.star", "DOCS", "changed")

# Every error code, read from the names of its pages in docs/errors/ (every_error_code_has_a_page
# ties the pages to the codes in src/), is in one of the groups, and none is retired.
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

def judge(pages: list[str]) -> Verdict:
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
    return judge(pages)

def drill(param: list[str]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (["E0101.md", "E0420.md", "E0802.md"], Verdict.Pass),
            (["E0101.md", "E0901.md"], Verdict.Fail),
            (["E0001.md"], Verdict.Fail),
            (["E101.md"], Verdict.Fail),
            (["E0101.txt"], Verdict.Fail),
            ([], Verdict.Fail),
        ])
    )
