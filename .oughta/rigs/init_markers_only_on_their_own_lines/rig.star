# Runs `oughta init --agents-md yes`, then a plain `oughta init`, in throwaway projects whose
# AGENTS.md mentions the markers inside a line of prose, and checks that the prose is kept as
# written and the section is the one on lines of its own.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "read", "run", "sandbox", "write")

START = "<!-- oughta:start -->"
END = "<!-- oughta:end -->"
PROSE = "# Mine\n\nSections sit between `%s` and `%s`; we leave them alone.\n" % (START, END)

# Each project's AGENTS.md before init: no section yet, an old one below the prose, or an old one
# whose markers have spaces around them.
SCENARIOS = {
    "indented_section": PROSE + "\n  " + START + "\nold text\n" + END + "  \nafter\n",
    "no_section": PROSE,
    "old_section": PROSE + "\n" + START + "\nold text\n" + END + "\n",
}

# The text before and after the section once init ran, by scenario: an indented section is
# updated where it is.
AROUND = {
    "indented_section": (PROSE + "\n  ", "  \nafter\n"),
    "no_section": (PROSE + "\n", "\n"),
    "old_section": (PROSE + "\n", "\n"),
}

# What happened in one project: the exit codes of both inits, what the second printed, and
# AGENTS.md after them.
Seen = record(name = str, exit_codes = list[int | None], second_stdout = str, text = str | None)

def problems_of(seen: Seen) -> list[str]:
    problems = []
    for code in seen.exit_codes:
        if code != 0:
            problems.append("%s: init exited %s" % (seen.name, code))
    if seen.text == None:
        return problems + ["%s: AGENTS.md is missing" % seen.name]
    lines = seen.text.split("\n")
    before, after = AROUND[seen.name]
    if not seen.text.startswith(before + START + "\n"):
        problems.append("%s: the prose isn't kept as written, followed by the section:\n%s" % (seen.name, seen.text))
    if len([l for l in lines if l.strip() == START]) != 1 or len([l for l in lines if l.strip() == END]) != 1:
        problems.append("%s: not exactly one section:\n%s" % (seen.name, seen.text))
    if "old text" in seen.text:
        problems.append("%s: the old section wasn't updated:\n%s" % (seen.name, seen.text))
    if not seen.text.endswith(END + after):
        problems.append("%s: the text after the section isn't kept:\n%s" % (seen.name, seen.text))
    for line in seen.second_stdout.splitlines():
        if line.startswith("AGENTS.md") or "the oughta section" in line:
            problems.append("%s: a current section not settled on re-run: %s" % (seen.name, line))
    return problems

def judge(seen: list[Seen]) -> Verdict:
    problems = []
    names = [s.name for s in seen]
    for name in sorted(SCENARIOS.keys()):
        if name not in names:
            problems.append("%s: not run" % name)
    for s in seen:
        problems += problems_of(s)
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    bin = oughta()
    names = sorted(SCENARIOS.keys())
    steps = []
    for name in names:
        steps += write(name + "/AGENTS.md", SCENARIOS[name])
        steps += run([bin, "init", "--agents-md", "yes", "--ci-setup", "none"], folder = name)
        steps += run([bin, "init"], folder = name)
        steps += read(name + "/AGENTS.md")
    done = sandbox(ctx, steps)
    if type(done) != "list":
        return done
    seen = []
    for n in range(len(names)):
        first, second, agents_md = done[3 * n], done[3 * n + 1], done[3 * n + 2]
        seen.append(Seen(
            name = names[n],
            exit_codes = [first["exit_code"], second["exit_code"]],
            second_stdout = second["stdout"],
            text = agents_md["text"],
        ))
    return judge(seen)

def drill(param: list[Seen]) -> Verdict:
    return judge(param)

SECTION = START + "\n## oughta\nRun `oughta help agents`.\n" + END + "\n"

def good(name: str) -> Seen:
    before, after = AROUND[name]
    return Seen(name = name, exit_codes = [0, 0], second_stdout = "", text = before + SECTION.rstrip("\n") + after)

def with_text(name: str, text: str) -> list[Seen]:
    others = [good(n) for n in sorted(SCENARIOS.keys()) if n != name]
    return others + [Seen(name = name, exit_codes = [0, 0], second_stdout = "", text = text)]

def main() -> Rig:
    # The section put where the markers are mentioned, inside the prose.
    inline = PROSE.replace("`%s` and `%s`" % (START, END), "`" + SECTION.strip() + "`")
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            ([good(n) for n in sorted(SCENARIOS.keys())], Verdict.Pass),
            # The indented section left alone, and a second one appended.
            (with_text("indented_section", SCENARIOS["indented_section"] + "\n" + SECTION), Verdict.Fail),
            (with_text("old_section", inline + "\n" + START + "\nold text\n" + END + "\n"), Verdict.Fail),
            (with_text("old_section", PROSE + "\n" + START + "\nold text\n" + END + "\n"), Verdict.Fail),
            (with_text("old_section", PROSE + "\n" + SECTION + "\n" + SECTION), Verdict.Fail),
            ([good("indented_section"), good("no_section"), Seen(name = "old_section", exit_codes = [0, 0], second_stdout = "AGENTS.md: the oughta section is out of date; left as it is.\n", text = PROSE + "\n" + SECTION)], Verdict.Fail),
            ([good("indented_section"), good("no_section"), Seen(name = "old_section", exit_codes = [2, 0], second_stdout = "", text = PROSE + "\n" + SECTION)], Verdict.Fail),
            ([good("indented_section"), good("no_section")], Verdict.Fail),
        ])
    )
