# The native tests show settled questions left alone without a terminal, where init never asks.
# On a terminal, where it does, this also runs `oughta init` in a throwaway project set up with
# AGENTS.md and both workflows current, typing only empty answers: it must ask nothing, mention
# neither AGENTS.md nor the workflows, and leave every file as it was.

load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "TestOutcomes", "drill_tests", "run_rig_tests")
load("shared:sandbox.star", "oughta", "read", "run", "sandbox")
load("rig:init_terminal_questions", "AGENTS", "CI", "RERUN", "SHOWN", "WORKFLOW")

FILES = ["AGENTS.md", WORKFLOW, RERUN]
SET_UP = ["init", "--agents-md", "yes", "--ci-setup", "github"]

# What init did on a terminal in the settled project: its exit code, what the terminal showed,
# and each of FILES before and after (None when missing).
Settled = record(exit_code = int | None, shown = str, before = dict[str, str | None], after = dict[str, str | None])

# A drill case: what the native tests showed, and what init did on a terminal.
Seen = record(tests = TestOutcomes, settled = Settled)

def judge_settled(seen: Settled) -> Verdict:
    if seen.exit_code == None:
        return Verdict.Fail("init on a terminal didn't end within 60 seconds; it showed:\n%s" % seen.shown)
    problems = []
    if seen.exit_code != 0:
        problems.append("init on a terminal exited %d: %s" % (seen.exit_code, seen.shown.strip()))
    shown = seen.shown.replace("\r\n", "\n")
    for text in SHOWN:
        if text in shown:
            problems.append("asked `%s`" % text)
    for name in ["AGENTS.md", ".github/workflows"]:
        if name in shown:
            problems.append("mentions %s:\n%s" % (name, shown))
    for path in FILES:
        if seen.before.get(path) == None:
            problems.append("`oughta %s` didn't create %s" % (" ".join(SET_UP), path))
        elif seen.after.get(path) != seen.before.get(path):
            problems.append("%s changed" % path)
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def files_at(done: list, at: int) -> dict[str, str | None]:
    return {path: done[at + i]["text"] for i, path in enumerate(FILES)}

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["init_treats_a_current_section_with_crlf_line_endings_as_settled", "init_ci_setup_github_writes_the_pinned_workflow", "init_rerun_without_flags_changes_nothing"])
    if verdict.kind != Verdict.Pass:
        return verdict
    bin = oughta()
    steps = run([bin] + SET_UP)
    for path in FILES:
        steps += read(path)
    # Empty answers, so a question asked anyway shows as asked rather than as waiting.
    steps += run([bin, "init"], input = "\n\n\n", terminal = True)
    for path in FILES:
        steps += read(path)
    done = sandbox(ctx, steps)
    if type(done) != "list":
        return done
    if done[0]["exit_code"] != 0:
        return Verdict.Fail("setting up failed: %s" % done[0]["stderr"])
    init = done[1 + len(FILES)]
    return judge_settled(Settled(
        exit_code = init["exit_code"],
        shown = init["stdout"] + init["stderr"],
        before = files_at(done, 1),
        after = files_at(done, 2 + len(FILES)),
    ))

def drill(param: Seen) -> Verdict:
    verdict = drill_tests(param.tests)
    if verdict.kind != Verdict.Pass:
        return verdict
    return judge_settled(param.settled)

FILE_TEXTS = {"AGENTS.md": "<!-- oughta:start -->\n## oughta\n<!-- oughta:end -->\n", WORKFLOW: "name: oughta\n", RERUN: "name: oughta rerun\n"}
GOOD = Settled(exit_code = 0, shown = "", before = FILE_TEXTS, after = FILE_TEXTS)

def changed_settled(exit_code: int | None = 0, shown: str = "", after: dict[str, str | None] = {}) -> Seen:
    files = dict(FILE_TEXTS)
    files.update(after)
    return Seen(tests = TEST_RUN_CASES[0][0], settled = Settled(exit_code = exit_code, shown = shown, before = FILE_TEXTS, after = files))

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [(Seen(tests = case, settled = GOOD), want) for case, want in TEST_RUN_CASES] + [
            # A settled question asked anyway, or mentioned.
            (changed_settled(shown = AGENTS + " "), Verdict.Fail),
            (changed_settled(shown = CI + " "), Verdict.Fail),
            (changed_settled(shown = "Left .github/workflows/oughta.yml as it is.\r\n"), Verdict.Fail),
            # A file written over, or removed.
            (changed_settled(after = {WORKFLOW: "name: oughta\n\n"}), Verdict.Fail),
            (changed_settled(after = {"AGENTS.md": None}), Verdict.Fail),
            # Waiting for an answer that never comes.
            (changed_settled(exit_code = None, shown = CI + " "), Verdict.Fail),
        ])
    )
