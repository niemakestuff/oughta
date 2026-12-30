# The docs teach that the check itself is inside the hashing boundary, and that a native test
# deciding a verdict lives in the rig folder. The check is this rig: it reads the docs and looks
# for the rule in each page that must state it.

load("shared:changed.star", "DOCS", "changed")

# Each page, with the phrases it must contain.
REQUIRED = {
    "docs/rig.md": ["Everything that decides your verdict must be inside them", "Running the subject to observe what it does (its program, its scripts) is what a probe is for", "only when your ought is about that code, never to check a behavior", "`oughta run` and `oughta lock` add a line under"],
    "docs/contract.md": ["Everything that decides your verdict must be inside them", "Running the subject to observe what it does (its program, its scripts) is what a probe is for", "only when your ought is about that code, never to check a behavior"],
    "docs/guide/hashing-boundary.md": ["Everything that decides your verdict must be inside them", "Running the subject to observe what it does (its program, its scripts) is what a probe is for", "only when your ought is about that code, never to check a behavior", "A native test that decides a verdict, kept in its rig folder"],
    "docs/audit.md": ["**The check is inside the boundary.**", "by running code outside them that judges the subject (a native test, a checking script) is `CONTRACT VIOLATION`", "Running the subject itself (its program, its scripts) to observe what it does is not: that's what a probe does."],
    "docs/design/hashing-boundary.md": ["Everything that decides a verdict is inside the boundary", "only for an ought about them"],
    "docs/migrate.md": ["never by running that test"],
    "docs/cookbook/native_tests.md": ["Use this recipe only for an ought about the suite itself", "A test that decides an ought's verdict lives in that ought's rig folder", "`oughta run` and `oughta lock` add a line under"],
    "docs/agents.md": ["with a native test that lives in the rig folder", "never by running a test outside it"],
}

def judge(texts: dict[str, str]) -> Verdict:
    missing = []
    for path in sorted(REQUIRED.keys()):
        text = texts.get(path)
        if text == None:
            missing.append("%s: not found" % path)
            continue
        for phrase in REQUIRED[path]:
            if phrase not in text:
                missing.append("%s: \"%s\"" % (path, phrase))
    if missing:
        return Verdict.Fail("the rule is missing from:\n" + "\n".join(missing))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    texts = {}
    for path in REQUIRED.keys():
        r = ctx.read_file(path)
        if r.is_ok:
            texts[path] = r.value
    return judge(texts)

def drill(ctx: ProbeContext, param: dict[str, str]) -> Verdict:
    return judge(param)

def all_pages() -> dict[str, str]:
    pages = {}
    for path in REQUIRED.keys():
        pages[path] = " ".join(REQUIRED[path])
    return pages

def without(path: str) -> dict[str, str]:
    pages = all_pages()
    pages.pop(path)
    return pages

def main() -> Rig:
    weakened = all_pages()
    # The finding-kinds table still names `CONTRACT VIOLATION`, but the boundary bullet names
    # another kind.
    weakened["docs/audit.md"] = "\n".join([
        "- **The check is inside the boundary.** A rig that checks a behavior by running code outside them that judges the subject (a native test, a checking script) is `WEAKER THAN INTENT`. Running the subject itself (its program, its scripts) to observe what it does is not: that's what a probe does.",
        "| `CONTRACT VIOLATION` | The rig breaks the rig contract. |",
    ])
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (all_pages(), Verdict.Pass),
            (without("docs/migrate.md"), Verdict.Fail),
            (weakened, Verdict.Fail),
        ])
    )
