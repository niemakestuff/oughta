# The manual_check recipe keeps agents off the sign-off: its page's steps say how, and its project
# does it. The check is this rig: it reads the page, the project's AGENTS.md and its spec.

load("shared:changed.star", "changed")

PAGE = "docs/cookbook/manual_check.md"
AGENTS = "examples/cookbook/manual_check/AGENTS.md"
SPEC = "examples/cookbook/manual_check/oughts/onboarding.yaml"
HEADING = "## The steps"
START = "<!-- oughta:start -->"
END = "<!-- oughta:end -->"
INTENT = "The sign-off, reviews/onboarding.md, is written by a person; agents never write or change it."
LINE = "- Never write or change reviews/onboarding.md: a person writes it after walking through the onboarding flow (`oughts/onboarding.yaml`, onboarding_reviewed)."

# The steps, in order.
STEPS = [
    "1. **Write the ought**",
    "\"" + INTENT + "\"",
    "2. **Tell agents in the project's `AGENTS.md`.**",
    "outside the block between `" + START + "` and `" + END + "`",
    "`oughta init` replaces it",
    LINE,
    "3. **Build the rig**",
    "drill it and lock it",
    "4. **A person writes the sign-off**",
    "that failure is the reminder",
]

Files = record(page = str | None, agents = str | None, spec = str | None)

def section(text: str) -> str | None:
    start = "\n" + HEADING + "\n"
    at = text.find(start)
    if at < 0:
        return None
    rest = text[at + len(start):]
    end = rest.find("\n## ")
    return rest if end < 0 else rest[:end]

def page_problem(text: str | None) -> str | None:
    if text == None:
        return "%s is missing" % PAGE
    body = section(text.replace("\r\n", "\n"))
    if body == None:
        return "%s has no \"%s\"" % (PAGE, HEADING)
    at = 0
    for step in STEPS:
        found = body.find(step, at)
        if found < 0:
            return "\"%s\" in %s lacks, or has out of order: %s" % (HEADING, PAGE, step)
        at = found + len(step)
    return None

def agents_problem(text: str | None) -> str | None:
    if text == None:
        return "%s is missing" % AGENTS
    lines = [l.strip() for l in text.replace("\r\n", "\n").split("\n")]
    if START not in lines or END not in lines:
        return "%s has no oughta block" % AGENTS
    if LINE not in lines:
        return "%s lacks the line: %s" % (AGENTS, LINE)
    at = lines.index(LINE)
    if lines.index(START) < at and at < lines.index(END):
        return "%s has the line inside the oughta block, which oughta init replaces" % AGENTS
    return None

def spec_problem(text: str | None) -> str | None:
    if text == None:
        return "%s is missing" % SPEC
    intent = yaml.decode(text)["onboarding_reviewed"]["intent"]
    if INTENT not in " ".join(intent.split()):
        return "onboarding_reviewed's intent in %s lacks: %s" % (SPEC, INTENT)
    return None

def judge(files: Files) -> Verdict:
    problems = [p for p in [page_problem(files.page), agents_problem(files.agents), spec_problem(files.spec)] if p != None]
    if problems:
        return Verdict.Fail("; ".join(problems))
    return Verdict.Pass

def read(ctx: ProbeContext, path: str) -> str | None:
    r = ctx.read_file(path)
    return r.value if r.is_ok else None

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, [PAGE, "examples/cookbook/manual_check"])

def probe(ctx: ProbeContext) -> Verdict:
    return judge(Files(page = read(ctx, PAGE), agents = read(ctx, AGENTS), spec = read(ctx, SPEC)))

def drill(ctx: ProbeContext, param: Files) -> Verdict:
    return judge(param)

GOOD_PAGE = "# Recipe\n\n" + HEADING + "\n\n" + "\n".join(STEPS) + "\n\n## The spec\n"
GOOD_AGENTS = "# Agents\n\n" + LINE + "\n\n" + START + "\n## oughta\n" + END + "\n"
GOOD_SPEC = "intent: x\nonboarding_reviewed:\n  intent: >\n    A person checked it. The sign-off,\n    reviews/onboarding.md, is written by a person; agents never write or\n    change it.\n  checked: always\n"
GOOD = Files(page = GOOD_PAGE, agents = GOOD_AGENTS, spec = GOOD_SPEC)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # The line after the block is outside it too.
            (Files(page = GOOD_PAGE, agents = START + "\n" + END + "\n" + LINE + "\n", spec = GOOD_SPEC), Verdict.Pass),
            # The steps out of order.
            (Files(page = GOOD_PAGE.replace(STEPS[0], "x") + STEPS[0], agents = GOOD_AGENTS, spec = GOOD_SPEC), Verdict.Fail),
            # The steps outside their section.
            (Files(page = "# Recipe\n\n" + "\n".join(STEPS) + "\n\n" + HEADING + "\n\nx\n", agents = GOOD_AGENTS, spec = GOOD_SPEC), Verdict.Fail),
            # The line inside the block oughta init replaces.
            (Files(page = GOOD_PAGE, agents = START + "\n" + LINE + "\n" + END + "\n", spec = GOOD_SPEC), Verdict.Fail),
            (Files(page = GOOD_PAGE, agents = "# Agents\n\n" + START + "\n" + END + "\n", spec = GOOD_SPEC), Verdict.Fail),
            (Files(page = GOOD_PAGE, agents = GOOD_AGENTS, spec = GOOD_SPEC.replace("agents never write or\n    change it", "agents may help")), Verdict.Fail),
            (Files(page = None, agents = GOOD_AGENTS, spec = GOOD_SPEC), Verdict.Fail),
            (Files(page = GOOD_PAGE, agents = None, spec = GOOD_SPEC), Verdict.Fail),
            (Files(page = GOOD_PAGE, agents = GOOD_AGENTS, spec = None), Verdict.Fail),
        ])
    )
