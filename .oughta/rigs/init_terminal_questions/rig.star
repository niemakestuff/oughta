# Runs `oughta init` on a terminal in throwaway projects, types the answers, and checks which
# questions it asked, how often, and what it created. The terminal is a pseudo-terminal on Linux
# and macOS; on Windows, a pair of pipes named as MSYS2 names a terminal's, which oughta takes
# for one, as it does in Git Bash.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "read", "run", "sandbox", "write")

AGENTS = "Add the oughta section to AGENTS.md (recommended)? [Y/n]"
UPDATE = "Update the oughta section in AGENTS.md? [Y/n]"
CI = "Run oughta's checks on GitHub Actions (recommended)? [Y/n]"
REPLACE = "Replace .github/workflows/oughta.yml? [y/N]"
ADD_RERUN = "Add .github/workflows/oughta-rerun.yml? [Y/n]"
NESTED = "create a separate project here? [y/N]"
AGAIN_YES_NO = "Please answer yes or no."
SHOWN = [AGENTS, UPDATE, CI, REPLACE, ADD_RERUN, NESTED, AGAIN_YES_NO]

WORKFLOW = ".github/workflows/oughta.yml"
RERUN = ".github/workflows/oughta-rerun.yml"
OLD_WORKFLOW = "name: old\n"
OLD_SECTION = "<!-- oughta:start -->\nan old section\n<!-- oughta:end -->\n"
# The diff init shows before asking to replace a differing workflow: its heading, and the line
# only in OLD_WORKFLOW.
DIFF_HEADING = WORKFLOW + " differs from the one this oughta writes (- yours, + this version's):"
DIFF_OLD_LINE = "- name: old"
SET_UP = ["init", "--agents-md", "no", "--ci-setup", "none"]
SET_UP_WITH_AGENTS_MD = ["init", "--agents-md", "yes", "--ci-setup", "none"]

# A project set up with `setup` (oughta's arguments, not on a terminal), and maybe a workflow
# that differs or an AGENTS.md holding OLD_SECTION; then `oughta init` on a terminal in its
# folder `folder`, typing `input`. It must ask each of SHOWN as often as `asked` says (0 if not
# there), and leave each file in `files`: "none" (missing), "section" (holding the current
# oughta section), "workflow" (this version's), "old" (OLD_WORKFLOW) or "there". With
# `diff_first`, the workflow's diff must come before the question whether to replace it.
Scenario = record(
    name = str,
    input = str,
    asked = dict[str, int],
    files = dict[str, str],
    setup = field(list[str], []),
    old_workflow = field(bool, False),
    old_section = field(bool, False),
    folder = field(str, ""),
    diff_first = field(bool, False),
)

SCENARIOS = [
    # Empty answers: AGENTS.md yes, CI yes.
    Scenario(name = "defaults", input = "\n\n", asked = {AGENTS: 1, CI: 1}, files = {"AGENTS.md": "section", WORKFLOW: "workflow"}),
    # Trimmed, in any case; anything else asks again.
    Scenario(name = "again", input = " maybe \n No \n github\n Yes \n", asked = {AGENTS: 2, AGAIN_YES_NO: 2, CI: 2}, files = {"AGENTS.md": "none", WORKFLOW: "workflow"}),
    Scenario(name = "y_and_n", input = "Y\nn\n", asked = {AGENTS: 1, CI: 1}, files = {"AGENTS.md": "section", WORKFLOW: "none"}),
    Scenario(name = "yes_and_no", input = "yes\nNO\n", asked = {AGENTS: 1, CI: 1}, files = {"AGENTS.md": "section", WORKFLOW: "none"}),
    Scenario(name = "n_and_n", input = "n\n N \n", asked = {AGENTS: 1, CI: 1}, files = {"AGENTS.md": "none", WORKFLOW: "none"}),
    # A re-run asks both questions again, yes by default.
    Scenario(name = "rerun", setup = SET_UP, input = "\n\n", asked = {AGENTS: 1, CI: 1}, files = {"AGENTS.md": "section", WORKFLOW: "workflow"}),
    # An out-of-date section: init asks to update it, yes by default.
    Scenario(name = "outdated", setup = SET_UP, old_section = True, input = "\n\n", asked = {UPDATE: 1, CI: 1}, files = {"AGENTS.md": "section", WORKFLOW: "workflow"}),
    # A differing workflow: shown, then replaced only on yes. The missing rerun workflow: added,
    # yes by default.
    Scenario(name = "keep_workflow", setup = SET_UP_WITH_AGENTS_MD, old_workflow = True, diff_first = True, input = "\n\n", asked = {REPLACE: 1, ADD_RERUN: 1}, files = {WORKFLOW: "old", RERUN: "there"}),
    Scenario(name = "replace_workflow", setup = SET_UP_WITH_AGENTS_MD, old_workflow = True, diff_first = True, input = "maybe\nyes\nn\n", asked = {REPLACE: 2, AGAIN_YES_NO: 1, ADD_RERUN: 1}, files = {WORKFLOW: "workflow", RERUN: "none"}),
    # Inside another project: a separate one only on yes.
    Scenario(name = "nested_no", setup = SET_UP, folder = "sub", input = "\n", asked = {NESTED: 1}, files = {"sub/.oughta/.gitignore": "none"}),
    Scenario(name = "nested_yes", setup = SET_UP, folder = "sub", input = "y\n\n\n", asked = {NESTED: 1, AGENTS: 1, CI: 1}, files = {"sub/.oughta/.gitignore": "there", "sub/AGENTS.md": "section"}),
]

# What init did in a scenario: its exit code, what the terminal showed, and each file's text
# (None when missing).
Seen = record(name = str, exit_code = int | None, shown = str, files = dict[str, str | None])

def file_problem(want: str, text: str | None) -> str | None:
    if want == "none" and text != None:
        return "was created"
    if want != "none" and text == None:
        return "is missing"
    if want == "section" and "<!-- oughta:start -->" not in text:
        return "has no oughta section"
    if want == "section" and "an old section" in text:
        return "still has the old oughta section"
    if want == "workflow" and not text.startswith("name: oughta\n"):
        return "isn't this version's workflow"
    if want == "old" and text != OLD_WORKFLOW:
        return "was replaced"
    return None

def scenario_problems(scenario: Scenario, seen: Seen) -> list[str]:
    if seen.exit_code == None:
        return ["%s: init didn't end within 60 seconds; it showed:\n%s" % (scenario.name, seen.shown)]
    problems = []
    if seen.exit_code != 0:
        problems.append("%s: init exited %d: %s" % (scenario.name, seen.exit_code, seen.shown.strip()))
    shown = seen.shown.replace("\r\n", "\n")
    for text in SHOWN:
        want = scenario.asked.get(text, 0)
        got = shown.count(text)
        if got != want:
            problems.append("%s: `%s` shown %d times, not %d" % (scenario.name, text, got, want))
    if scenario.diff_first:
        problems += diff_problems(scenario.name, shown)
    for path in sorted(scenario.files.keys()):
        found = file_problem(scenario.files[path], seen.files.get(path))
        if found != None:
            problems.append("%s: %s %s" % (scenario.name, path, found))
    return problems

def diff_problems(name: str, shown: str) -> list[str]:
    heading = shown.find(DIFF_HEADING + "\n")
    if heading < 0:
        return ["%s: no diff heading `%s`" % (name, DIFF_HEADING)]
    old_line = shown.find("\n" + DIFF_OLD_LINE + "\n", heading)
    if old_line < 0:
        return ["%s: the diff doesn't show `%s`" % (name, DIFF_OLD_LINE)]
    question = shown.find(REPLACE)
    if question >= 0 and question < old_line:
        return ["%s: `%s` asked before the diff ends" % (name, REPLACE)]
    return []

def judge(seen: list[Seen]) -> Verdict:
    by_name = {s.name: s for s in seen}
    problems = []
    for scenario in SCENARIOS:
        s = by_name.get(scenario.name)
        if s == None:
            problems.append("%s: not run" % scenario.name)
        else:
            problems += scenario_problems(scenario, s)
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def steps_of(bin: str, scenario: Scenario) -> list[str]:
    steps = []
    if scenario.setup:
        steps += run([bin] + scenario.setup, folder = scenario.name)
    if scenario.old_workflow:
        steps += write(scenario.name + "/" + WORKFLOW, OLD_WORKFLOW)
    if scenario.old_section:
        steps += write(scenario.name + "/AGENTS.md", OLD_SECTION)
    folder = scenario.name
    if scenario.folder != "":
        folder += "/" + scenario.folder
    steps += run([bin, "init"], input = scenario.input, terminal = True, folder = folder)
    for path in sorted(scenario.files.keys()):
        steps += read(scenario.name + "/" + path)
    return steps

def probe(ctx: ProbeContext) -> Verdict:
    bin = oughta()
    steps = []
    for scenario in SCENARIOS:
        steps += steps_of(bin, scenario)
    done = sandbox(ctx, steps)
    if type(done) != "list":
        return done
    seen = []
    at = 0
    for scenario in SCENARIOS:
        if scenario.setup:
            if done[at]["exit_code"] != 0:
                return Verdict.Fail("%s: setting up failed: %s" % (scenario.name, done[at]["stderr"]))
            at += 1
        init = done[at]
        at += 1
        files = {}
        for path in sorted(scenario.files.keys()):
            files[path] = done[at]["text"]
            at += 1
        seen.append(Seen(name = scenario.name, exit_code = init["exit_code"], shown = init["stdout"] + init["stderr"], files = files))
    return judge(seen)

def drill(param: list[Seen]) -> Verdict:
    return judge(param)

def text_for(want: str) -> str | None:
    return {"none": None, "section": "<!-- oughta:start -->\n## oughta\n<!-- oughta:end -->\n", "workflow": "name: oughta\n\non:\n", "old": OLD_WORKFLOW, "there": ""}[want]

def as_seen(scenario: Scenario) -> Seen:
    shown = ""
    if scenario.diff_first:
        shown += DIFF_HEADING + "\r\n" + DIFF_OLD_LINE + "\r\n+ name: oughta\r\n"
    for text in SHOWN:
        for _ in range(scenario.asked.get(text, 0)):
            shown += text + " \r\n"
    files = {path: text_for(want) for path, want in scenario.files.items()}
    return Seen(name = scenario.name, exit_code = 0, shown = shown, files = files)

def good() -> list[Seen]:
    return [as_seen(s) for s in SCENARIOS]

def changed_seen(name: str, exit_code: int | None, shown: str | None, files: dict[str, str | None]) -> list[Seen]:
    out = []
    for s in good():
        if s.name != name:
            out.append(s)
            continue
        new_files = dict(s.files)
        new_files.update(files)
        out.append(Seen(name = name, exit_code = exit_code, shown = shown if shown != None else s.shown, files = new_files))
    return out

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (good(), Verdict.Pass),
            # An empty answer taken as no for AGENTS.md.
            (changed_seen("defaults", 0, None, {"AGENTS.md": None}), Verdict.Fail),
            # An empty answer taken as no for CI.
            (changed_seen("defaults", 0, None, {WORKFLOW: None}), Verdict.Fail),
            # "maybe" or "github" taken as an answer instead of asking again.
            (changed_seen("again", 0, AGENTS + " " + AGAIN_YES_NO + " " + AGENTS + " " + CI, {}), Verdict.Fail),
            # " Yes " not taken.
            (changed_seen("again", 0, None, {WORKFLOW: None}), Verdict.Fail),
            # An out-of-date section offered as a new one, or left as it was.
            (changed_seen("outdated", 0, AGENTS + " " + CI, {}), Verdict.Fail),
            (changed_seen("outdated", 0, None, {"AGENTS.md": OLD_SECTION}), Verdict.Fail),
            # A re-run that didn't ask.
            (changed_seen("rerun", 0, CI, {"AGENTS.md": None}), Verdict.Fail),
            # A differing workflow replaced by default.
            (changed_seen("keep_workflow", 0, None, {WORKFLOW: "name: oughta\n"}), Verdict.Fail),
            # A differing workflow's replacement asked about without its diff, or before it.
            (changed_seen("keep_workflow", 0, REPLACE + " " + ADD_RERUN, {}), Verdict.Fail),
            (changed_seen("keep_workflow", 0, REPLACE + " \r\n" + DIFF_HEADING + "\r\n" + DIFF_OLD_LINE + "\r\n" + ADD_RERUN, {}), Verdict.Fail),
            (changed_seen("replace_workflow", 0, DIFF_HEADING + "\r\n" + REPLACE + " " + AGAIN_YES_NO + " " + REPLACE + " " + ADD_RERUN, {}), Verdict.Fail),
            # A nested project created by default.
            (changed_seen("nested_no", 0, None, {"sub/.oughta/.gitignore": "rigs/*/state/\n"}), Verdict.Fail),
            # Waiting for an answer that never comes.
            (changed_seen("defaults", None, AGENTS + " ", {}), Verdict.Fail),
            (changed_seen("y_and_n", 2, None, {}), Verdict.Fail),
            (good()[1:], Verdict.Fail),
        ])
    )
