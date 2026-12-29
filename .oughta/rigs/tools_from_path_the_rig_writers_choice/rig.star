# The pages that speak of unpinned tools say the same thing about them, and the pinning recipe
# starts with the tools that read no pin file. The check is this rig: it reads each page.

load("shared:changed.star", "DOCS", "changed")

SAME = "A tool run from `PATH` (`python`, `node`, `bash`, `cargo`) is unpinned and unprotected: a change to it won't show as drift. That's the rig writer's choice; pin it when the ought must not pass on a different version"
POINTER = " (`oughta help cookbook/pinning`)."

# Each page, and what it must say.
PAGES = {
    "docs/rig.md": [SAME + POINTER],
    "docs/guide/hashing-boundary.md": [SAME + POINTER],
    "docs/design/hashing-boundary.md": [SAME + POINTER],
    "docs/cookbook/pinning.md": [SAME + "."],
    "docs/agents.md": ["- `oughta help cookbook/pinning`: pinning the tools a rig runs: `python`, `node`"],
}

PINNING = "docs/cookbook/pinning.md"
FIRST = "\n## A tool that reads no pin file\n"
DOCKER = "Dockerfile"

def problems(pages: dict[str, str | None]) -> list[str]:
    found = []
    for path, needed in PAGES.items():
        text = pages.get(path)
        if text == None:
            found.append("%s is missing" % path)
            continue
        text = text.replace("\r\n", "\n")
        for phrase in needed:
            if phrase not in text:
                found.append("%s lacks: %s" % (path, phrase))
    pinning = pages.get(PINNING)
    if pinning != None:
        pinning = pinning.replace("\r\n", "\n")
        first = pinning.find(FIRST)
        sections = pinning.find("\n## ")
        if first < 0 or first != sections or pinning.find(DOCKER) < first:
            found.append("%s doesn't start with \"%s\", before its Docker example" % (PINNING, FIRST.strip()))
    return found

def judge(pages: dict[str, str | None]) -> Verdict:
    found = problems(pages)
    if found:
        return Verdict.Fail("; ".join(found))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    pages = {}
    for path in PAGES:
        r = ctx.read_file(path)
        pages[path] = r.value if r.is_ok else None
    return judge(pages)

def drill(ctx: ProbeContext, param: dict[str, str | None]) -> Verdict:
    return judge(param)

def good() -> dict[str, str | None]:
    pages = {path: "# Page\n\n" + "\n".join(needed) + "\n" for path, needed in PAGES.items()}
    pages[PINNING] = "# Pinning\n\n" + SAME + ".\n" + FIRST + "\nKeep the version.\n\n## Docker\n\nA Dockerfile.\n"
    return pages

def without(path: str, old: str, new: str) -> dict[str, str | None]:
    pages = good()
    pages[path] = pages[path].replace(old, new)
    return pages

def missing(path: str) -> dict[str, str | None]:
    pages = good()
    pages[path] = None
    return pages

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (good(), Verdict.Pass),
            # Calling it a fact to disclose, not the rig writer's choice.
            (without("docs/rig.md", "That's the rig writer's choice; ", ""), Verdict.Fail),
            (without("docs/guide/hashing-boundary.md", "pin it when", "pin it if"), Verdict.Fail),
            (without("docs/design/hashing-boundary.md", POINTER, "."), Verdict.Fail),
            (without(PINNING, "unprotected", "fine"), Verdict.Fail),
            (without("docs/agents.md", "`python`, `node`", "Docker"), Verdict.Fail),
            # The Docker example first.
            (without(PINNING, SAME + ".\n", SAME + ".\n\n## Docker first\n\nA Dockerfile.\n"), Verdict.Fail),
            (without(PINNING, FIRST, "\n## Other\n"), Verdict.Fail),
            (missing("docs/rig.md"), Verdict.Fail),
        ])
    )
