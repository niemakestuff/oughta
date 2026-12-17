load("shared:changed.star", "DOCS", "changed")

TOPICS = ["agents", "rig", "spec", "triage", "audit", "migrate", "feedback", "contract"]

# What `oughta help` printed, and the topics whose own `oughta help TOPIC` failed or was empty.
Help = record(listing = str, unprintable = list[str])

def listed(listing: str, topic: str) -> bool:
    for line in listing.splitlines():
        if line.strip().startswith("- `%s`" % topic):
            return True
    return False

def judge(shown: Help) -> Verdict:
    unlisted = [topic for topic in TOPICS if not listed(shown.listing, topic)]
    problems = []
    if len(unlisted) > 0:
        problems.append("`oughta help` doesn't list: %s" % ", ".join(unlisted))
    if len(shown.unprintable) > 0:
        problems.append("`oughta help TOPIC` fails or prints nothing for: %s" % ", ".join(shown.unprintable))
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, DOCS)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    listing = ctx.run_command(["cargo", "run", "-q", "--", "help"])
    if not listing.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % listing.error.message)
    if listing.value.exit_code != 0:
        return Verdict.Fail("`oughta help` exited %d:\n%s" % (listing.value.exit_code, listing.value.standard_error))
    unprintable = []
    for topic in TOPICS:
        result = ctx.run_command(["cargo", "run", "-q", "--", "help", topic])
        if not result.is_ok:
            return Verdict.Unknown("could not run cargo: %s" % result.error.message)
        if result.value.exit_code != 0 or result.value.standard_output.strip() == "":
            unprintable.append(topic)
    return judge(Help(listing = listing.value.standard_output, unprintable = unprintable))

def drill(param: Help) -> Verdict:
    return judge(param)

FULL = "## Topics\n\n- `agents`: For agents\n- `rig`: Rigs\n- `spec`: The spec\n- `triage`: Triage\n- `audit`: Audits\n- `migrate`: Migration\n- `feedback`: Feedback\n- `contract`: The rig contract\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Help(listing = FULL, unprintable = []), Verdict.Pass),
            (Help(listing = "## Topics\n\n- `contract`: The rig contract\n- `guide/glossary`: Glossary\n", unprintable = []), Verdict.Fail),
            (Help(listing = FULL, unprintable = ["triage"]), Verdict.Fail),
        ])
    )
