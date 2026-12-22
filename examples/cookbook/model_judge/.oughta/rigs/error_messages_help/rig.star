# error_messages_help: a model judges what code can't, the tone of the error messages.
# JUDGE is the command that asks the model: any command that takes a prompt and prints the
# answer, for example `claude` (Claude Code). The rig names none: set JUDGE in the environment,
# or the probe is UNKNOWN. It's run as JUDGE --print --model MODEL with the prompt on its
# standard input, as `claude` takes it: give another command its own arguments.
# The rubric is rubric.md in this folder: editing it is drift, like editing this file.

MODEL = "claude-opus-5-5"    # exact: another model is another check
SUBJECT = "messages/errors.txt"
RUBRIC = ".oughta/rigs/error_messages_help/rubric.md"

# What the judge printed: its output on success, its errors and output otherwise.
Answer = record(exit_code = int, text = str)

# The decision logic, shared by the probe and the drill probe. The rubric asks for one line,
# PASS or FAIL: reason; the last line counts, and anything else is UNKNOWN, not FAIL.
def judge(answer: Answer) -> Verdict:
    if answer.exit_code != 0:
        return Verdict.Unknown("the judge failed (exit code %d): %s" % (answer.exit_code, answer.text.strip()[:200]))
    lines = [line.strip() for line in answer.text.splitlines() if line.strip()]
    if not lines:
        return Verdict.Unknown("the judge gave no answer")
    last = lines[-1]
    if last == "PASS":
        return Verdict.Pass
    if last.startswith("FAIL:") and last[len("FAIL:"):].strip():
        return Verdict.Fail(last[len("FAIL:"):].strip())
    return Verdict.Unknown("the judge's answer isn't PASS or FAIL: " + last[:200])

# Whenever messages/errors.txt changes, and on every run while the last verdict isn't PASS.
# The store holds the text the model last judged, so an unchanged file costs no model call.
def cue(ctx: CueContext[str]) -> bool:
    text = ctx.read_file(SUBJECT)
    state = text.value if text.is_ok else ""
    base = ctx.read_store()
    ctx.write_store(state)
    last = ctx.previous_reading
    if base == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return base != state

def probe(ctx: ProbeContext, JUDGE: str = "") -> Verdict:
    if not JUDGE:
        return Verdict.Unknown("set JUDGE to the command that asks the model")
    rubric = ctx.read_file(RUBRIC)
    if not rubric.is_ok:
        return Verdict.Unknown(rubric.error.message)
    text = ctx.read_file(SUBJECT)
    if not text.is_ok:
        return Verdict.Unknown("can't read %s: %s" % (SUBJECT, text.error.message))
    prompt = rubric.value + "\n--- " + SUBJECT + "\n" + text.value
    result = ctx.run_command([JUDGE, "--print", "--model", MODEL], timeout_in_ms = 120000, standard_input = prompt)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)    # JUDGE not found, or no answer in time
    out = result.value
    if out.exit_code == 0:
        return judge(Answer(exit_code = 0, text = out.standard_output))
    return judge(Answer(exit_code = out.exit_code, text = out.standard_error + out.standard_output))

def drill_case(param: Answer) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 150000)
        .drill_probe(drill_case, cases = [
            (Answer(exit_code = 0, text = "PASS\n"), Verdict.Pass),
            (Answer(exit_code = 0, text = "Each message is calm and says what to do.\nPASS\n"), Verdict.Pass),
            (Answer(exit_code = 0, text = "FAIL: \"You entered an invalid date\" blames the user\n"), Verdict.Fail),
            (Answer(exit_code = 0, text = "FAIL:\n"), Verdict.Unknown),
            (Answer(exit_code = 0, text = "Mostly fine, but the second message is borderline.\n"), Verdict.Unknown),
            (Answer(exit_code = 0, text = ""), Verdict.Unknown),
            (Answer(exit_code = 1, text = "API Error: 529 overloaded\n"), Verdict.Unknown),
        ])
    )
