# oughta help rig teaches judging with a model, in its section "Judging with a model". The check
# is this rig: it reads docs/rig.md and looks for each point in that section, so a point dropped
# or moved elsewhere on the page fails.

load("shared:changed.star", "DOCS", "changed")

PAGE = "docs/rig.md"
HEADING = "### Judging with a model"

# The section runs from its heading to the next heading of level 2.
END = "\n## "

PHRASES = [
    "doesn't require checks to be deterministic",
    "calls no AI model itself",
    "Starlark is deterministic",
    "may run any command",
    "any command that takes a prompt and prints an answer",
    "a parameter with no default",
    "tone",
    "whether the docs match",
    "wording",
    "in a file in the rig folder",
    "Name the model exactly",
    "fixed answer format",
    "`Verdict.Unknown`",
    "the answer isn't clear",
    "the model is unavailable",
    "the model's answer as `param`",
    "both verdicts",
    "cost",
    "flaky answers",
    "`oughta help cookbook/model_judge`",
]

def section(text: str) -> str | None:
    start = "\n" + HEADING + "\n"
    at = text.find(start)
    if at < 0:
        return None
    rest = text[at + len(start):]
    end = rest.find(END)
    return rest if end < 0 else rest[:end]

def judge(text: str | None) -> Verdict:
    if text == None:
        return Verdict.Fail("%s is missing" % PAGE)
    body = section(text.replace("\r\n", "\n"))
    if body == None:
        return Verdict.Fail("%s has no \"%s\"" % (PAGE, HEADING))
    missing = [p for p in PHRASES if p not in body]
    if missing:
        return Verdict.Fail("\"%s\" in %s lacks: %s" % (HEADING, PAGE, "; ".join(missing)))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    r = ctx.read_file(PAGE)
    return judge(r.value if r.is_ok else None)

def drill(ctx: ProbeContext, param: str | None) -> Verdict:
    return judge(param)

def page(body: str) -> str:
    return "# Title\n\n" + HEADING + "\n\n" + body + "\n\n## Next\n"

def main() -> Rig:
    every = "\n".join(PHRASES)
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (page(every), Verdict.Pass),
            (page("\n".join(PHRASES[1:])), Verdict.Fail),
            (page("x") + every, Verdict.Fail),
            ("# Title\n\n" + every, Verdict.Fail),
            (None, Verdict.Fail),
        ])
    )
